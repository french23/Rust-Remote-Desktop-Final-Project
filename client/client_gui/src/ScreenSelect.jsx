import { useEffect, useState } from 'react';
import { useNavigate, useLocation } from 'react-router-dom';
import { invoke } from '@tauri-apps/api/tauri';
import './App.css';

function ScreenSelectPage() {
    const [screens, setScreens] = useState([]);
    const navigate = useNavigate();
    const location = useLocation();
    const streamCode = location.state?.streamCode;
    const isStreamActive = location.state?.isStreamActive;
    const [status, setStatus] = useState('');

    useEffect(() => {
        const loadScreens = async () => {
            const count = await invoke('get_screen_count');
            const results = [];
            for (let i = 0; i < count; i++) {
                const screen = await invoke('get_available_screen', { id: i });
                results.push({ id: i, url: screen });
            }
            setScreens(results);
        };

        loadScreens();
    }, []);

    const handleScreenSelect = async (screenId) => {
        if (isStreamActive === true ) {
            //TODO: add logic for changing screens
            return;
        }
        try {
            setStatus("Starting Stream...")
            invoke('start_screen_streaming', {
                streamerCode: streamCode,
                id: screenId
            });

            setStatus("Stream Started!")
            navigate('/stream-control', { state: { streamCode } });
        } catch (err) {
            console.error('Error starting screen stream:', err);
        }
    };

    const handleCancel = () => {
        navigate('/');
    };

    return (
        <div className="container">
            <div className="header">
                <img src="/bearbytes-logo.svg" className="logo tauri" alt="BearBytes Logo" />
                <h1 className="center-title">BearBytes Screen Select</h1>
            </div>
            <div className="screen-selection">
                <h2>Select a screen to share:</h2>
                {screens.length === 0 && <p>Loading previews...</p>}
                {screens.map(screen => (
                    <div
                        key={screen.id}
                        className="screen-option"
                        onClick={() => handleScreenSelect(screen.id)}
                    >
                        <img
                            src={screen.url}
                            alt={`Screen ${screen.id}`}
                            width="100%"
                            height="100%"
                            style={{ borderRadius: '8px', objectFit: 'cover' }}
                        />
                    </div>
                ))}
                <button className="cancel-button" onClick={handleCancel} style={{ marginTop: '2em' }}>
                    Cancel
                </button>
            </div>

            <p style={{ marginTop: '2em', fontStyle: 'italic' }}>Stream Code: {streamCode}</p>
            <p style={{ marginTop: '2em', fontStyle: 'italic' }}>{status}</p>
        </div>

    );
}

export default ScreenSelectPage;