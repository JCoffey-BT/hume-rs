use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use reqwest::{Client, Response};
use rodio::{OutputStream, Sink};
use std::io::Cursor;

async fn hume_talk(client: &Client, hume_api_key: &str, message: &str)-> Response{
    let hume_api_token = std::env::var(hume_api_key).expect("HUME_API_KEY must be set");
    let auth_token:String = format!("{}", hume_api_token);

    let mut headers = HeaderMap::new();

    headers.insert(
        "X-Hume-Api-Key",
        HeaderValue::from_str(&auth_token).expect("Invalid header value - X-Hume-Api-Key")
    );

    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json")
    );
    print!("Headers set up successfully.\n");
    
    let body = json!({
        "utterances": [
            {
                "text": message,
                "voice": {
                    "id": "3cc28278-d44e-4419-b400-bde01eb6e34d"
                }, 
                "instant_mode": true    // default setting, but just to put it in
            }
        ],
        "instant_mode": true
    });
    print!("Body set up successfully.\n");

    let resp = client
        .post("https://api.hume.ai/v0/tts/stream/json")
        .headers(headers)
        .json(&body)
        .send()
        .await;

    print!("Response sent.\n");
    return resp.expect("Failed to get response from Hume API");

}

async fn play_audio_from_response(resp: Response) {
    let stream_handle = open_default_output_stream().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();
}



#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let client = reqwest::Client::new();
    let resp = hume_talk(&client, "HUME_API_KEY", "Beauty is no quality in things themselves: It exists merely in the mind which contemplates them.").await;
    print!("{:?}", resp.text().await.unwrap());
}


    


