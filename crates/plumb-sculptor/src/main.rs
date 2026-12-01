use app::{parse_open_arg, App, AppProfile};
use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut application = App::with_profile(AppProfile::Sculptor, parse_open_arg());
    event_loop.run_app(&mut application).unwrap();
}
