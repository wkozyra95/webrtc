use std::sync::Arc;

use anyhow::Result;
use reqwest::header::{HeaderMap, HeaderValue};
use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::{MediaEngine, MIME_TYPE_H264, MIME_TYPE_OPUS, MIME_TYPE_VP8};
use webrtc::api::APIBuilder;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::rtp_transceiver::rtp_codec::{
    RTCRtpCodecCapability, RTCRtpCodecParameters, RTPCodecType,
};
use webrtc::rtp_transceiver::rtp_transceiver_direction::RTCRtpTransceiverDirection;
use webrtc::rtp_transceiver::{RTCPFeedback, RTCRtpTransceiverInit};
use webrtc::track::track_local::track_local_static_rtp::TrackLocalStaticRTP;

#[tokio::main]
async fn main() -> Result<()> {
    let mut media_engine = MediaEngine::default();

    // This will work with Twitch if vp8 is registered after h264
    media_engine.register_codec(vp8_codec(), RTPCodecType::Video)?;
    for codec in h264_codecs() {
        media_engine.register_codec(codec, RTPCodecType::Video)?;
    }
    media_engine.register_codec(opus_codec(), RTPCodecType::Audio)?;

    let registry = register_default_interceptors(Registry::new(), &mut media_engine)?;

    let api = APIBuilder::new()
        .with_media_engine(media_engine)
        .with_interceptor_registry(registry)
        .build();

    let config = RTCConfiguration {
        ice_servers: vec![RTCIceServer {
            ..Default::default()
        }],
        ..Default::default()
    };
    let pc = api.new_peer_connection(config).await?;

    let video_track = pc
        .add_transceiver_from_kind(
            RTPCodecType::Video,
            Some(RTCRtpTransceiverInit {
                direction: RTCRtpTransceiverDirection::Sendonly,
                send_encodings: vec![],
            }),
        )
        .await?;

    let _audio_track = pc
        .add_transceiver_from_kind(
            RTPCodecType::Audio,
            Some(RTCRtpTransceiverInit {
                direction: RTCRtpTransceiverDirection::Sendonly,
                send_encodings: vec![],
            }),
        )
        .await?;

    let offer = pc.create_offer(None).await?;
    let answer = send_offer(&offer).await?;
    //let answer = fake_send_offer(&offer).await?;
    pc.set_local_description(offer).await?;
    pc.set_remote_description(answer).await?;

    let sender = video_track.sender().await;

    let params = sender.get_parameters().await;
    println!("Params {params:?}");

    sender
        .replace_track(Some(Arc::new(TrackLocalStaticRTP::new(
            params.rtp_parameters.codecs[0].capability.clone(),
            "video".to_string(),
            "webrtc-rs".to_string(),
        ))))
        .await?;

    Ok(())
}

fn h264_codecs() -> Vec<RTCRtpCodecParameters> {
    vec![
        RTCRtpCodecParameters {
            capability: RTCRtpCodecCapability {
                mime_type: MIME_TYPE_H264.to_owned(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line:
                    "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42001f"
                        .to_owned(),
                rtcp_feedback: video_rtcp_feedback(),
            },
            payload_type: 102,
            ..Default::default()
        },
        RTCRtpCodecParameters {
            capability: RTCRtpCodecCapability {
                mime_type: MIME_TYPE_H264.to_owned(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line:
                    "level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=42001f"
                        .to_owned(),
                rtcp_feedback: video_rtcp_feedback(),
            },
            payload_type: 127,
            ..Default::default()
        },
        RTCRtpCodecParameters {
            capability: RTCRtpCodecCapability {
                mime_type: MIME_TYPE_H264.to_owned(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line:
                    "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=42e01f"
                        .to_owned(),
                rtcp_feedback: video_rtcp_feedback(),
            },
            payload_type: 125,
            ..Default::default()
        },
        RTCRtpCodecParameters {
            capability: RTCRtpCodecCapability {
                mime_type: MIME_TYPE_H264.to_owned(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line:
                    "level-asymmetry-allowed=1;packetization-mode=0;profile-level-id=42e01f"
                        .to_owned(),
                rtcp_feedback: video_rtcp_feedback(),
            },
            payload_type: 108,
            ..Default::default()
        },
        RTCRtpCodecParameters {
            capability: RTCRtpCodecCapability {
                mime_type: MIME_TYPE_H264.to_owned(),
                clock_rate: 90000,
                channels: 0,
                sdp_fmtp_line:
                    "level-asymmetry-allowed=1;packetization-mode=1;profile-level-id=640032"
                        .to_owned(),
                rtcp_feedback: video_rtcp_feedback(),
            },
            payload_type: 123,
            ..Default::default()
        },
    ]
}

fn vp8_codec() -> RTCRtpCodecParameters {
    RTCRtpCodecParameters {
        capability: RTCRtpCodecCapability {
            mime_type: MIME_TYPE_VP8.to_owned(),
            clock_rate: 90000,
            channels: 0,
            sdp_fmtp_line: "".to_owned(),
            rtcp_feedback: video_rtcp_feedback(),
        },
        payload_type: 96,
        ..Default::default()
    }
}

fn opus_codec() -> RTCRtpCodecParameters {
    RTCRtpCodecParameters {
        capability: RTCRtpCodecCapability {
            mime_type: MIME_TYPE_OPUS.to_owned(),
            clock_rate: 48000,
            channels: 2,
            sdp_fmtp_line: "minptime=10;useinbandfec=1".to_owned(),
            rtcp_feedback: vec![],
        },
        payload_type: 111,
        ..Default::default()
    }
}

fn video_rtcp_feedback() -> Vec<RTCPFeedback> {
    vec![
        RTCPFeedback {
            typ: "goog-remb".to_owned(),
            parameter: "".to_owned(),
        },
        RTCPFeedback {
            typ: "ccm".to_owned(),
            parameter: "fir".to_owned(),
        },
        RTCPFeedback {
            typ: "nack".to_owned(),
            parameter: "".to_owned(),
        },
        RTCPFeedback {
            typ: "nack".to_owned(),
            parameter: "pli".to_owned(),
        },
    ]
}

pub async fn send_offer(offer: &RTCSessionDescription) -> Result<RTCSessionDescription> {
    let mut headers = HeaderMap::new();
    headers.append("Content-Type", HeaderValue::from_static("application/sdp"));
    headers.append("Authorization", HeaderValue::from_static("Bearer <token>"));

    let response = reqwest::Client::new()
        .post("https://g.webrtc.live-video.net:4443/v2/offer")
        .headers(headers)
        .body(offer.sdp.clone())
        .send()
        .await?
        .error_for_status()?;
    let body = response.text().await?;

    let answer = RTCSessionDescription::answer(body)?;
    Ok(answer)
}

pub async fn fake_send_offer(offer: &RTCSessionDescription) -> Result<RTCSessionDescription> {
    let mut media_engine = MediaEngine::default();

    for codec in h264_codecs() {
        media_engine.register_codec(codec, RTPCodecType::Video)?;
    }
    media_engine.register_codec(opus_codec(), RTPCodecType::Audio)?;

    let registry = register_default_interceptors(Registry::new(), &mut media_engine)?;

    let api = APIBuilder::new()
        .with_media_engine(media_engine)
        .with_interceptor_registry(registry)
        .build();

    let config = RTCConfiguration {
        ice_servers: vec![RTCIceServer {
            ..Default::default()
        }],
        ..Default::default()
    };
    let pc = api.new_peer_connection(config).await?;

    let _video_track = pc
        .add_transceiver_from_kind(
            RTPCodecType::Video,
            Some(RTCRtpTransceiverInit {
                direction: RTCRtpTransceiverDirection::Recvonly,
                send_encodings: vec![],
            }),
        )
        .await?;

    let _audio_track = pc
        .add_transceiver_from_kind(
            RTPCodecType::Audio,
            Some(RTCRtpTransceiverInit {
                direction: RTCRtpTransceiverDirection::Recvonly,
                send_encodings: vec![],
            }),
        )
        .await?;

    pc.set_remote_description(offer.clone()).await?;
    let answer = pc.create_answer(None).await?;
    pc.set_local_description(answer.clone()).await?;

    Ok(answer)
}
