import { Link } from "react-router-dom";

export default function Navbar() {
  return (
    <nav className="navbar">
      <span className="navbar-brand">🌍 Stellar AidFlow</span>
      <div className="navbar-links">
        <Link to="/">Dashboard</Link>
        <Link to="/campaigns">Campaigns</Link>
        <Link to="/vouchers">Vouchers</Link>
      </div>
    </nav>
  );
}
