import React, { useRef, useEffect, useState } from "react";

import "./styles/dashboard.css";

import AccessResponse from "./AccessResponse";

import { useNavigate } from "react-router-dom";

import { getStream, getDataChannel } from "./StreamStore";

function Tracker() {
  const videoRef = useRef(null);

  const [popup, setPopup] = useState(null);

  const [isFading, setIsFading] = useState(false);

  const nav = useNavigate();

  const [accessed, setAccessed] = useState(false);

  const [lastRequestTime, setLastRequestTime] = useState(null);

  const [isHovered, setIsHovered] = useState(false);

  const stream = getStream();

  const [channel, setChannel] = useState(null);

  // Redirect back if no stream

  useEffect(() => {
    const dc = getDataChannel();
    if (dc) setChannel(dc);
  }, []);

  useEffect(() => {
    if (!stream) {
      setPopup({
        message: "No stream found",

        icon: (
          <i
            className="bx bx-error"
            style={{ fontSize: "80px", color: "red" }}
          ></i>
        ),
      });
      setTimeout(() => {
        setIsFading(true);
        setTimeout(() => {
          setPopup(null);
          setIsFading(false);
        }, 500);
      }, 3000);
    }
  }, [stream, nav]);

  // Attach stream to video and request fullscreen

  useEffect(() => {
    const videoEl = videoRef.current;

    if (stream && videoEl) {
      videoEl.srcObject = stream;

      videoEl.play().catch(console.error);

      // Try full‐screen

      if (videoEl.requestFullscreen) {
        videoEl.requestFullscreen().catch((err) => {
          console.warn("Fullscreen request failed:", err);

          // fallback to CSS stretch

          videoEl.style.position = "fixed";

          videoEl.style.top = "0";

          videoEl.style.left = "0";

          videoEl.style.width = "100vw";

          videoEl.style.height = "100vh";
        });
      }
    }
  }, [stream]);

  useEffect(() => {
    if (!channel || channel.readyState !== "open") return;

    channel.onmessage = (e) => {
      try {
        const msg = JSON.parse(e.data);
        if (msg.type === "access-granted") {
          setAccessed(true);
          setPopup({
            message: "Request Accepted",
            icon: (
              <i
                className="bx bx-check"
                style={{ fontSize: "120px", color: "lightgreen" }}
              />
            ),
          });
          setTimeout(() => {
            setIsFading(true);
            setTimeout(() => {
              setPopup(null);
              setIsFading(false);
            }, 500);
          }, 3000);
        }
        if (msg.type === "access-denied") {
          setAccessed(false);
          setPopup({
            message: "Request Denied",
            icon: (
              <i
                className="bx bx-x"
                style={{ fontSize: "120px", color: "red" }}
              />
            ),
          });
          setTimeout(() => {
            setIsFading(true);
            setTimeout(() => {
              setPopup(null);
              setIsFading(false);
            }, 500);
          }, 3000);
        }
      } catch (err) {
        console.warn("Failed to parse incoming messages", err);
      }
    };

    const sendClick = (e) => {
      if (!accessed || channel.readyState !== "open") return;
      const msg = {
        type: "mouse-click",

        x: ((e.clientX / window.innerWidth) * 100).toFixed(3),

        y: ((e.clientY / window.innerHeight) * 100).toFixed(3),
      };

      channel.send(JSON.stringify(msg));
    };

    const sendKey = (e) => {
      if (!accessed || channel.readyState !== "open") return;

      const msg = {
        type: "key-press",

        key: e.key,

        ctrl: e.ctrlKey,

        shift: e.shiftKey,

        alt: e.altKey,
      };

      channel.send(JSON.stringify(msg));
    };

    window.addEventListener("click", sendClick);

    window.addEventListener("keydown", sendKey);
  

    return () => {
      window.removeEventListener("click", sendClick);

      window.removeEventListener("keydown", sendKey);
    
    };
  }, [channel, accessed]);

  const handleRequestAccess = () => {
    const now = Date.now();
    if (accessed) {
      setAccessed(false);
      setPopup({
        message: "Access Returned",
        icon: (
          <i
            className="bx bx-left-arrow-circle"
            style={{ fontSize: "80px", color: "white" }}
          />
        ),
      });
      setTimeout(() => {
        setIsFading(true);
        setTimeout(() => {
          setPopup(null);
          setIsFading(false);
        }, 500);
      }, 3000);
      return;
    }

    if (lastRequestTime && now - lastRequestTime < 2 * 60 * 1000) {
      setPopup({
        message: "Please wait 2 minutes before re-requesting.",
        icon: (
          <i
            className="bx bx-time"
            style={{ fontSize: "80px", color: "orange" }}
          />
        ),
      });
      setTimeout(() => {
        setIsFading(true);
        setTimeout(() => {
          setPopup(null);
          setIsFading(false);
        }, 500);
      }, 3000);
      return;
    }

    setLastRequestTime(now);
    setPopup({
      message: "Requesting Access",
      icon: (
        <div className="loader" style={{ borderTop: "5px solid #6495ED" }} />
      ),
    });

    try {
      if (!channel || channel.readyState !== "open") {
        throw new Error("DataChannel not ready");
      }
      channel.send(JSON.stringify({ type: "request-access" }));
      console.log("[Tracker] Request Access Sent");
    } catch (err) {
      console.error("Failed to send access request:", err);
    }
  };

  const handleLeave = () => nav("/");

  return (
    <div style={{ height: "100vh", padding: "2rem", overflow: "hidden" }}>
      <video
        ref={videoRef}
        autoPlay
        playsInline
        className="fullscreen-video"
        style={{ width: "100%", height: "100%", objectFit: "cover" }}
      />

      <div
        className="dashboard-wrapper"
        onMouseEnter={() => setIsHovered(true)}
        onMouseLeave={() => setIsHovered(false)}
      >
        <div
          className="dashboard"
          style={{
            opacity: isHovered ? 1 : 0,

            pointerEvents: isHovered ? "auto" : "none",
          }}
        >
          <button
            className="dashboard-button top-button"
            onClick={handleRequestAccess}
            disabled={!channel}
          >
            {accessed ? (
              <>
                <i
                  className="bx bx-log-out-circle"
                  style={{ color: "#e02f2f" }}
                />

                <span>Return Access</span>
              </>
            ) : (
              <>
                <i
                  className="bx bx-log-in-circle"
                  style={{ color: "#36a023" }}
                />

                <span>Request Access</span>
              </>
            )}
          </button>

          <button
            className="dashboard-button bottom-button"
            onClick={handleLeave}
          >
            <i className="bx bx-log-out" />

            <span>Leave</span>
          </button>
        </div>
      </div>

      {popup && (
        <AccessResponse
          message={popup.message}
          icon={popup.icon}
          fadeOut={isFading}
        />
      )}
    </div>
  );
}

export default Tracker;
