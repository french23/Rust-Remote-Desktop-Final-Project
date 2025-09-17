import React, { useState, useEffect } from "react";
import { useNavigate } from "react-router-dom";
import "./styles/Home.css";
import AccessResponse from "./AccessResponse";
import logo from "./images/bearbytes-logo.svg";
import { setStream, setDataChannel, getDataChannel } from "./StreamStore";

const BASE_URL = "http://18.191.66.67:8080";

function Home() {
    const nav = useNavigate();
    const [accessCode, setAccessCode] = useState("");
    const [popup, setPopup] = useState(null);
    const [isFading, setIsFading] = useState(false);
    const [displayName, setDisplayName] = useState("");
    
    const [gotStream, setGotStream] = useState(false);
    const [gotDC, setGotDC] = useState(false);
    const [tempStream, setTempStream] = useState(false);
    const [tempDC, setTempDC] = useState(false);


    const servers = {
        iceServers: [
            {
                urls: [ "stun:ws-turn2.xirsys.com" ]
            },
            {
                username: "alth5k7uF89aup9rc8JrhOokJ-YFPlLv3NVNcnLESDc3auo8HIPwwzx-tsSnQINfAAAAAGgiYpNmcmVuY2gyMw==",
                credential: "d22ac318-2f74-11f0-a7e5-0242ac140004",
                urls: [
                    "turn:ws-turn2.xirsys.com:80?transport=udp",
                    "turn:ws-turn2.xirsys.com:3478?transport=udp",
                    "turn:ws-turn2.xirsys.com:80?transport=tcp",
                    "turn:ws-turn2.xirsys.com:3478?transport=tcp",
                    "turns:ws-turn2.xirsys.com:443?transport=tcp",
                    "turns:ws-turn2.xirsys.com:5349?transport=tcp"
                ]
            }
        ],
        iceCandidatePoolSize: 10
    };

    const handleNameChange = (e) => {
        if (e.target.value.length <= 15) setDisplayName(e.target.value);
    };

    const handleInputChange = (e) => setAccessCode(e.target.value);

    const toTracker = async () => {
        console.log("[Home] Access Code:", accessCode);
        setPopup({
            message: "Joining Stream",
            icon: <div className="loader" style={{ borderTop: "5px solid #6495ED" }} />,
        });

        try {
            const pc = new RTCPeerConnection(servers);
            console.log("[Home] PeerConnection created", pc);

            pc.ondatachannel = (event) => {
              const dc = event.channel;
              console.log("[Home] Received DataChannel:", dc.label);

              dc.onopen = () => {
                console.log("[Home] Data Channel is open");
                setDataChannel(dc);
                setTempDC(dc);
                setGotDC(true);
                console.log("[DATA CHANNEL 1]:", getDataChannel());
              }

              dc.onmessage = (event) => {
                console.log("[Home] Message from streamer:", event.data);
              }

              dc.onerror = (e) => console.error("[Home] DataChannel error:", e);
              dc.onclose = () => console.log("[Home] DataChannel closed");
            }

            pc.onconnectionstatechange = () =>
                console.log("[Home] PeerConnection state →", pc.connectionState);

            pc.onicegatheringstatechange = () =>
                console.log("[Home] ICE gathering state →", pc.iceGatheringState);

            pc.onsignalingstatechange = () =>
                console.log("[Home] Signaling state →", pc.signalingState);

            pc.onicecandidate = (event) => {
                if (event.candidate) {
                    console.log("[Home] Local ICE:", event.candidate);
                    fetch(`${BASE_URL}/ice/${accessCode}`, {
                        method: "POST",
                        headers: { "Content-Type": "application/json" },
                        body: JSON.stringify({
                            candidate: event.candidate.candidate,
                            sdpMid: event.candidate.sdpMid,
                            sdpMLineIndex: event.candidate.sdpMLineIndex,
                        }),
                    })
                        .then(() => console.log("[Home] ICE posted"))
                        .catch((err) => console.error("[Home] ICE POST error", err));
                }
            };

            pc.ontrack = (event) => {
                console.log("[Home] Track event", event);
                const stream = event.streams[0];
                console.log("[Home] Received stream:", stream);
                setPopup({
                    message: "Connected!",
                    icon: <i className="bx bx-check-circle" style={{ fontSize: "80px", color: "green" }} />,
                });
                setTempStream(stream);
                setGotStream(true);

                const statsInterval = setInterval(async () => {
                    const stats = await pc.getStats();
                    stats.forEach((report) => {
                        if (report.type === "inbound-rtp" && report.kind === "video") {
                            console.log("[Home] 📊 inbound-rtp stats:", report);
                        }
                    });
                }, 2000);

                setTimeout(() => {
                    setIsFading(true);
                    setTimeout(() => {
                        clearInterval(statsInterval);
                        setPopup(null);
                        setIsFading(false);
                        setStream(stream, getDataChannel());
                        console.log("STREAM IS SET");
                        if (getDataChannel() !== null) {
                            console.log("Data Channel set");
                            console.log("[DATA CHANNEL 2]:", getDataChannel());
                        }
                    }, 500);
                }, 3000);
            };

            // 1) Fetch SDP offer
            const offerResp = await fetch(`${BASE_URL}/sdp/${accessCode}`);
            const sdpOffer = await offerResp.json();
            console.log("[Home] Received SDP offer:", sdpOffer);

            await pc.setRemoteDescription(
                new RTCSessionDescription({ type: sdpOffer.message_type, sdp: sdpOffer.sdp })
            );
            console.log("[Home] ✅ Remote description set");

            // 2) Create & send answer
            const answer = await pc.createAnswer();
            await pc.setLocalDescription(answer);
            console.log("[Home] ✅ Local description set", answer);

            await fetch(`${BASE_URL}/sdp/${accessCode}`, {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    message_type: "answer",
                    sdp: pc.localDescription.sdp,
                    candidate: null,
                    streamer_id: accessCode,
                }),
            });
            console.log("[Home] SDP answer posted");

            // 3) Poll for remote ICE candidates until ICE is connected
            console.log("[Home] SDP answer posted, now polling remote ICE…");
            const added = new Set();
            const iceInterval = setInterval(async () => {
                try {
                    const resp = await fetch(`${BASE_URL}/ice/${accessCode}`);
                    if (!resp.ok) return;
                    const remoteIces = await resp.json();
                    for (const c of remoteIces) {
                        const key = `${c.candidate}|${c.sdpMid}|${c.sdpMLineIndex}`;
                        if (!added.has(key)) {
                            added.add(key);
                            await pc.addIceCandidate(new RTCIceCandidate(c));
                            console.log("[Home] 📥 Added remote ICE candidate", c);
                        }
                    }
                } catch (e) {
                    console.warn("[Home] ICE polling error:", e);
                }
            }, 200);

            pc.oniceconnectionstatechange = () => {
                console.log("[Home] ICE state →", pc.iceConnectionState);
                if (pc.iceConnectionState === "connected" || pc.iceConnectionState === "completed") {
                    clearInterval(iceInterval);
                    console.log("[Home] Stopped ICE polling");
                }
            };
        } catch (err) {
            console.error("[Home] Connection failed:", err);
            setPopup({
                message: "Connection Failed",
                icon: <i className="bx bx-error" style={{ fontSize: "80px", color: "red" }} />,
            });
            setTimeout(() => {
                setIsFading(true);
                setTimeout(() => {
                    setPopup(null);
                    setIsFading(false);
                    nav("/tracker");
                }, 500);
            }, 3000);
        }
    };

    useEffect(() => {
        if (gotDC && gotStream && tempDC && tempStream) {
            console.log("Both Stream and DataChannel received!");
            setStream(tempStream, tempDC);
            nav("/tracker");
        }
    }, [gotDC, gotStream, tempDC, tempStream])


    return (
        <div className="home-container">
            <img src={logo} alt="BearBytes Logo" className="logo start" />
            <h1 className="title-text">BearBytes Streaming Service</h1>
            <div className="input-container">
                <input
                    type="text"
                    placeholder="Enter Access Code"
                    value={accessCode}
                    onChange={handleInputChange}
                    className="input-text"
                />
                <button onClick={toTracker} className="input-button">
                    <i className="bx bx-right-arrow" style={{ color: "black", fontSize: "20px", paddingBottom: "8px", paddingLeft: "3px" }}></i>
                </button>
            </div>
            {popup && <AccessResponse message={popup.message} icon={popup.icon} fadeOut={isFading} />}
        </div>
    );
}

export default Home;