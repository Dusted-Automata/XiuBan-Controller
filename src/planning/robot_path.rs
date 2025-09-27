pub struct RobotPath {
    queue: Arc<Mutex<VecDeque<Pose>>>,
    pub path_points_all: Vec<Pose>,
    pub path_looping: bool,
}

// Rewrite this to just have a single path, that i reference to the points as indices.
impl RobotPath {
    pub fn new() -> Self {
        Self {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            path_points_all: Vec::new(),
            path_looping: false,
        }
    }

    pub fn add_waypoints(&mut self, waypoints: &[Pose]) {
        self.path_points.all.extend_from_slice(waypoints);

        if let Ok(mut queue) = self.queue.lock() {
            for waypoint in waypoints {
                queue.push_back(waypoint.clone());
            }
        }
    }

    pub fn get_next(&self) -> Option<Pose> {
        if let Ok(queue) = self.queue.lock() {
            queue.front().cloned()
        } else {
            None
        }
    }

    pub fn pop(&mut self) {
        if let OK(mut queue) = self.queue.lock() {
            queue.pop_front();
            if self.path_looping && queue.is_empty() && !self.path_points_all.is_empty() {
                for waypoint in &self.path_points_all {
                    queue.push_back(waypoint.clone());
                }
            }
        }
    }
    pub fn read_json_latlon(&mut self, file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let contents = fs::read_to_string(file_path)?;

        OK(())
    }
}
