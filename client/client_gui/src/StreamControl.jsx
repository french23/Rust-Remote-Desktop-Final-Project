import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import {useLocation, useNavigate} from 'react-router-dom';
import './App.css';

function StreamControl() {
    const [streamDuration, setDuration] = useState(0);
    const [status, setStatus] = useState();
    const navigate = useNavigate();
    const location = useLocation();
    const streamCode = location.state?.streamCode;


    useEffect(() => {
        const interval = setInterval(() => {
            setDuration(prev => prev + 1);
        }, 1000);
        return () => clearInterval(interval);
    }, []);

    const formatTime = (totalSeconds) => {
        const hours = String(Math.floor(totalSeconds / 3600)).padStart(2, '0');
        const minutes = String(Math.floor((totalSeconds % 3600) / 60)).padStart(2, '0');
        const seconds = String(totalSeconds % 60).padStart(2, '0');
        return `${hours}:${minutes}:${seconds}`;
    };

    const changeScreen = async () => {
        //TODO add functionality that allows select-screen to change screen aswell
        // navigate('/select-screen', { state: { streamCode } });
        navigate('/select-screen', {
            state: {
                streamCode : streamCode,
                isStreamActive: true
            }
        });
    }

    const endStream = async () => {
        //TODO add end stream function
        navigate('/');
    }

    return (
        <div className="container">
            <div className="header">
                <img src="/bearbytes-logo.svg" className="logo tauri" alt="BearBytes Logo" />
                <h1 className="center-title">BearBytes Stream Control</h1>
            </div>

            <div className="stream-timer">
                <span className="timer-text">{formatTime(streamDuration)}</span>
            </div>
            <div className="row">
                <button className="button" onClick={changeScreen}>Change Screen</button>
                <button className="button" onClick={endStream}>Stop Stream</button>
            </div>



            {streamCode && (
                <div className="stream-code-box" style={{ marginTop: '2em', textAlign: 'center', fontSize: '1.1em' }}>
                    <strong>Stream Code:</strong> {streamCode}
                    <button className="clipboard-button"
                        onClick={() => {
                            navigator.clipboard.writeText(streamCode);
                            setStatus("Copied to clipboard!");
                            setTimeout(() => setStatus(''), 2000);
                        }}
                        title="Copy to clipboard"
                    >
                        📋
                    </button>
                </div>
            )}

            <p style={{ marginTop: '2em', fontStyle: 'italic' }}>{status}</p>
        </div>


    );
}

export default StreamControl;