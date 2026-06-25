use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct AshbyResponse {
    pub data: Option<AshbyData>,
}

#[derive(Deserialize, Debug)]
pub struct AshbyData {
    #[serde(rename = "jobBoard")]
    pub job_board: Option<AshbyJobBoard>,
}

#[derive(Deserialize, Debug)]
pub struct AshbyJobBoard {
    #[serde(rename = "jobPostings")]
    pub job_postings: Vec<AshbyJobPosting>,
}

#[derive(Deserialize, Debug)]
pub struct AshbyJobPosting {
    pub id: String,
    pub title: String,
    #[serde(rename = "locationName")]
    pub location_name: Option<String>,
    #[serde(rename = "workplaceType")]
    pub _workplace_type: Option<String>,
    #[serde(rename = "employmentType")]
    pub employment_type: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct Root {
    pub companies: Vec<ReadyToTouchCompany>,
}

#[derive(Deserialize, Debug)]
pub struct ReadyToTouchCompany {
    pub id: i64,
    pub name: String,
    pub r#type: String,
    pub industries: Option<Vec<ReadyToTouchIndustry>>,
    pub linkedin_profile: Option<ReadyToTouchLinkedinProfile>,
}

#[derive(Deserialize, Debug)]
pub struct ReadyToTouchIndustry {
    #[serde(rename = "id")]
    pub _id: i64,
    pub name: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct ReadyToTouchLinkedinProfile {
    pub alias: Option<String>,
}
