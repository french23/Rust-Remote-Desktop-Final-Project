import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { useNavigate } from 'react-router-dom';
import './App.css';

function HomePage() {
    const [streamCode, setStreamCode] = useState('');
    const [status, setStatus] = useState('');
    const navigate = useNavigate();
    const [loading, setLoading] = useState(false);

    useEffect(() => {
        const generateRandomCode = () => {
            const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';
            let code = '';
            for (let i = 0; i < 10; i++) {
                code += chars.charAt(Math.floor(Math.random() * chars.length));
            }
            return code;
        };
        setStreamCode(generateRandomCode());
    }, []);

    const handleStart = async () => {
        if (!streamCode) {
            setStatus("No stream code.");
            return;
        }
        if (loading) {
            setStatus("Loading...");
            return;
        }

        // navigate('/select-screen', { state: { streamCode } });
        navigate('/select-screen', {
            state: {
                streamCode : streamCode,
                isStreamActive: false
            }
        });
    };

    return (
        <div className="container">
            <div className="header">
                <img src="/bearbytes-logo.svg" className="logo tauri" alt="BearBytes Logo" />
                <h1 className="center-title">BearBytes Stream Control</h1>
            </div>

            <div className="header">
                <input
                    value={streamCode}
                    onChange={(e) => {
                        let value = e.target.value;
                        value = value.replace(/\s/g, '');
                        if (value.length > 20) {
                            value = value.slice(0, 20);
                        }
                        setStreamCode(value);
                    }}
                    style={{textAlign: 'center' }}
                />
            </div>

            <div className="row">
                <button className="logo start" onClick={handleStart} style={{ margin: '2em' }}>
                    Start Stream
                </button>
            </div>

            {streamCode && (
                <div style={{ marginTop: '1.5em', fontSize: '1.2em' }}>
                    <strong>Stream Code:</strong> {streamCode}
                </div>
            )}

            <p style={{ marginTop: '2em', fontStyle: 'italic' }}>{status}</p>
        </div>
    );
}

export default HomePage;
