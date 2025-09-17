import React from 'react';
import './styles/AccessResponse.css'

const AccessResponse = ({ message, icon, fadeOut }) => {
    return (
        <div className={`popup ${fadeOut ? 'fade-out' : ''}`}>
            <div className="popup-message">{message}</div>
            <div className="popup-icon">{icon}</div>
        </div>
    );
};

export default AccessResponse;