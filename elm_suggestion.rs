enum Stimuli {
    Camera(CameraStimuli),
    Temperature(TempStimuli),
    ...
}


enum Response {
    Motor(MotorResponse),
    Light(LightResponse),
}

impl Robot for MyRobot {
    type Input = Stimuli,
    type Output = Response,
    
    fn detect(&self) -> Stimuli;
    fn process(&mut self, stimuli: Stimuli) -> Response;
    fn actuate(&mut self, response: Response);
}

fn run<R: Robot>(robot: R) {
    loop {
        let stimuli = robot.detect();
        let response = robot.process(stimuli);
        robot.actuate(response);
    }
}
