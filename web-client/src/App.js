import React from 'react';
import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import Home from './Home';
import Tracker from './Tracker';

function App() {

    
    return (
        <Router>
            <Routes>
                <Route path="/" element={<Home />} />
                <Route path="/tracker" element={<Tracker />} /> 
            </Routes>
        </Router>
    )
}

export default App;