use crate::app::{AppApi, Config};
use crate::app::logic::LogicItems;
use crate::app::util::ProgressTracker;
use log::info;
use rayon::{ThreadPool, ThreadPoolBuilder, current_num_threads};
use std::any::Any;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};
use vulkano::sync::GpuFuture;
use vulkano::sync::future::FenceSignalFuture;

type GpuFence = FenceSignalFuture<Box<dyn GpuFuture + Send>>;
type TaskResult = Box<dyn Any + Send>;

pub struct TimingItems {
    // public
    pub frame_component_durations: FrameComponentDurations,

    // configuration
    pub show_frame_times: bool,
    pub min_frame_duration: Duration,
    pub async_on_main: AsyncOnMain,

    // access through methods

    // private
    frame_start_moments: VecDeque<Instant>,
}

enum TaskStatusInternal {
    Pending(Arc<ProgressTracker>),
    Done(TaskResult, Duration)
}

pub enum TaskStatus<T> {
    Inactive,
    Pending(Arc<ProgressTracker>),
    Done(T, Duration)
}

pub struct AsyncOnMain {
    gpu_start_send: Sender<(GpuFence, Instant)>,
    gpu_end_recv: Receiver<Duration>,

    threadpool: ThreadPool,

    task_result_send: Sender<(String, TaskResult, Duration)>,
    task_result_recv: Receiver<(String, TaskResult, Duration)>,
    task_results: BTreeMap<String, TaskStatusInternal>,
}

struct AsyncOnHelper {
    gpu_start_recv: Receiver<(GpuFence, Instant)>,
    gpu_end_send: Sender<Duration>,

    gpu_fence: Option<GpuFence>,
    gpu_start: Option<Instant>,
}

pub struct TaskHelper<T> {
    phantom: PhantomData<T>,
    name: String
}

pub struct TimingApi<'api> {
    pub frame_duration: f32,
    pub min_frame_duration: &'api mut Duration,
    async_on_main: &'api mut AsyncOnMain,
}

pub struct FrameComponentDurations {
    pub base_logic_duration: Option<Duration>,
    pub ui_duration: Option<Duration>,
    pub render_cpu_duration: Option<Duration>,
    pub render_gpu_duration: Option<Duration>,
    pub gpu_prep_duration: Option<Duration>,
}

impl TimingItems {

    pub fn new(config: &Config) -> Self {
        let now = Instant::now();

        let min_frame_duration = Duration::from_secs_f32(1.0 / config.fps_limit as f32);
        let mut frame_start_moments: VecDeque<Instant> = VecDeque::new();
        frame_start_moments.push_back(now - min_frame_duration);
        frame_start_moments.push_back(now);

        let threadpool = ThreadPoolBuilder::new()
            .num_threads(current_num_threads() - 1)
            .build().unwrap();

        let (gpu_start_send, gpu_start_recv) = channel();
        let (gpu_end_send, gpu_end_recv) = channel();
        let (task_result_send, task_result_recv) = channel();

        let async_on_main = AsyncOnMain {
            gpu_start_send,
            gpu_end_recv,
            threadpool,
            task_result_send,
            task_result_recv,
            task_results: BTreeMap::new(),
        };

        let mut async_helper = AsyncOnHelper {
            gpu_start_recv,
            gpu_end_send,
            gpu_fence: None,
            gpu_start: None,
        };

        thread::Builder::new()
            .name("async_helper".into())
            .spawn(move || {
                loop {
                    async_helper.check_gpu();
                    thread::sleep(Duration::from_micros(50));
                }
            }).unwrap();

        TimingItems {
            frame_component_durations: FrameComponentDurations::empty(),
            frame_start_moments,
            min_frame_duration,
            show_frame_times: config.show_frame_times,
            async_on_main,
        }
    }

    pub fn get_frame_duration(&self) -> f32 {
        if self.frame_start_moments.len() != 2 {
            panic!("Not enough frame moments in queue");
        }
        let back = *self.frame_start_moments.back().unwrap();
        let front = *self.frame_start_moments.front().unwrap();
        (back - front).as_secs_f32()
    }

    pub fn new_frame_start(&mut self,
                           logic_items: &LogicItems,
    ) -> bool {
        let frame_start_moments = &mut self.frame_start_moments;
        let frame_component_durations = &mut self.frame_component_durations;
        let now = Instant::now();
        let duration_since_last_start = now.duration_since(*frame_start_moments.back().unwrap());

        if let Some(duration) = self.async_on_main.try_recv_gpu_end() {
            frame_component_durations.render_gpu_duration = Some(duration);
        }

        let frame_duration_passed = duration_since_last_start > self.min_frame_duration;
        let gpu_prep_duration = frame_component_durations.gpu_prep_duration;
        let render_gpu_duration = frame_component_durations.render_gpu_duration;

        let new_frame_start = frame_duration_passed
            && (gpu_prep_duration.is_none() || render_gpu_duration.is_some());

        if new_frame_start {
            frame_start_moments.push_back(now);
            frame_start_moments.pop_front();

            if self.show_frame_times {
                info!("Frame {:5} | {}", logic_items.get_frame_id(), self.frame_component_durations);
            }

            self.frame_component_durations = FrameComponentDurations::empty();
        }

        new_frame_start
    }
}

impl AsyncOnMain {

    pub fn send_gpu_start(&self, fence: GpuFence) {
        self.gpu_start_send.send((fence, Instant::now())).unwrap();
    }

    fn try_recv_gpu_end(&self) -> Option<Duration> {
        self.gpu_end_recv.try_recv().map_or(None, |x| { Some(x) })
    }

    fn submit_task<T: Send + 'static>(&mut self, name: String,
                                      task: impl FnOnce() -> T + Send + 'static)
    {
        self.submit_progress_task(name, 1, |_| { task() })
    }

    fn submit_progress_task<T: Send + 'static>(&mut self, name: String, total_work: u64,
                                        task: impl FnOnce(Arc<ProgressTracker>) -> T + Send + 'static)
    {
        let name_ = name.clone();
        let progress_tracker = Arc::new(ProgressTracker::new(total_work));

        let progress_tracker_clone = progress_tracker.clone();
        let task_result_send_clone = self.task_result_send.clone();

        self.threadpool.spawn(move || {
            let start = Instant::now();
            let result = Box::new(task(progress_tracker_clone));
            let duration = start.elapsed();
            task_result_send_clone.send((name_, result, duration)).unwrap();
        });

        self.task_results.insert(name, TaskStatusInternal::Pending(progress_tracker.clone()));
    }

    fn receive_task_results(&mut self) {
        for (name, result, duration) in self.task_result_recv.try_iter() {
            self.task_results.insert(name, TaskStatusInternal::Done(result, duration));
        }
    }

    fn get_task_status<T: 'static>(&mut self, name: String) -> TaskStatus<T> {
        if let Some(opt_result) = self.task_results.get(&name) {
            match opt_result {
                TaskStatusInternal::Pending(progress_tracker) => {
                    TaskStatus::Pending(progress_tracker.clone())
                }
                TaskStatusInternal::Done(_, _) => {
                    let TaskStatusInternal::Done(result, duration) = self.task_results.remove(&name).unwrap() else {
                        unreachable!();
                    };
                    TaskStatus::Done(*result.downcast::<T>().unwrap(), duration)
                }
            }
        } else {
            TaskStatus::Inactive
        }
    }
}

impl AsyncOnHelper {

    fn check_gpu(&mut self) {
        if let Ok((gpu_fence, gpu_start)) = self.gpu_start_recv.try_recv() {
            self.gpu_fence = Some(gpu_fence);
            self.gpu_start = Some(gpu_start);
        }
        if self.gpu_fence.is_some() {
            let gpu_fence_ref = self.gpu_fence.as_mut().unwrap();

            if gpu_fence_ref.is_signaled().unwrap() {
                let duration = self.gpu_start.unwrap().elapsed();
                gpu_fence_ref.cleanup_finished();

                self.gpu_end_send.send(duration).unwrap();
                self.gpu_fence = None;
                self.gpu_start = None;
            }
        }
    }
}

pub fn task_helper<T>(name: &str) -> TaskHelper<T> {
    TaskHelper {
        phantom: PhantomData,
        name: name.into()
    }
}

impl<T: Send + 'static> TaskHelper<T> {

    pub fn submit_task(&mut self, app_api: &mut AppApi,
                       task: impl FnOnce() -> T + Send + 'static)
    {
        app_api.timing_api.async_on_main.submit_task(self.name.clone(), task)
    }

    pub fn submit_progress_task(&mut self, app_api: &mut AppApi, total_work: u64,
                                task: impl FnOnce(Arc<ProgressTracker>) -> T + Send + 'static)
    {
        app_api.timing_api.async_on_main.submit_progress_task(self.name.clone(), total_work, task);
    }

    pub fn get_task_status(&mut self, app_api: &mut AppApi,) -> TaskStatus<T> {
        app_api.timing_api.async_on_main.get_task_status(self.name.clone())
    }
}

impl FrameComponentDurations {

    pub fn empty() -> Self {
        FrameComponentDurations {
            base_logic_duration: None,
            ui_duration: None,
            render_cpu_duration: None,
            render_gpu_duration: None,
            gpu_prep_duration: None,
        }
    }

    fn display_duration(duration: Option<Duration>) -> String {
        match duration {
            None => {format!("{:>4}", "--")}
            Some(duration) => {format!("{:4.1}", duration.as_secs_f32() * 1000.0)}
        }
    }
}

impl Display for FrameComponentDurations {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "gpu prep: {}, render cpu: {}, render gpu: {}, ui: {}, base logic: {}",
               Self::display_duration(self.gpu_prep_duration),
               Self::display_duration(self.render_cpu_duration),
               Self::display_duration(self.render_gpu_duration),
               Self::display_duration(self.ui_duration),
               Self::display_duration(self.base_logic_duration),
        )
    }
}

impl TimingApi<'_> {
    
    pub fn new(timing_items: &'_ mut TimingItems) -> TimingApi<'_> {
        timing_items.async_on_main.receive_task_results();

        TimingApi {
            frame_duration: timing_items.get_frame_duration(),
            min_frame_duration: &mut timing_items.min_frame_duration,
            async_on_main: &mut timing_items.async_on_main,
        }
    }
}
