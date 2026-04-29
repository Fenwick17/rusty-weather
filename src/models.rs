use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse {
    location: LocationResponse,
    current: CurrentWeatherResponse,
}

#[derive(Debug, Serialize, Deserialize)]
struct LocationResponse {
    name: String,
    region: String,
    country: String,
    localtime: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct CurrentWeatherResponse {}
