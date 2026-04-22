use poise::Modal;

#[derive(Debug, Modal)]
#[name = "Bug Report"]
pub struct BugModal {
    #[name = "Description"]
    #[placeholder = "Describe the bug you encountered..."]
    #[paragraph]
    #[min_length = 10]
    pub description: String,

    #[name = "Steps to Reproduce (optional)"]
    #[placeholder = "1. Go to...\n2. Click on...\n3. See error"]
    #[paragraph]
    pub steps: Option<String>,
}

#[derive(Debug, Modal)]
#[name = "Feature Request"]
pub struct FeatureModal {
    #[name = "Feature Description"]
    #[placeholder = "Describe the feature you'd like..."]
    #[paragraph]
    #[min_length = 10]
    pub request: String,
}
