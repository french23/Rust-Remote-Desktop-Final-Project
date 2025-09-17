import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import HomePage from './HomePage.jsx';
import ScreenSelectPage from './ScreenSelect.jsx';
import StreamControl from "./StreamControl.jsx";

function App() {
    return (
        <Router>
            <Routes>
                <Route path="/" element={<HomePage />} />
                <Route path="/select-screen" element={<ScreenSelectPage />} />
                <Route path="/stream-control" element={<StreamControl />} />
            </Routes>
        </Router>
    );
}
export default App;