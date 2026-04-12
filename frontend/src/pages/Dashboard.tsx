export default function Dashboard() {
  // TODO: fetch live stats from backend/Stellar network
  const stats = [
    { label: "Total Campaigns", value: "—" },
    { label: "Total Disbursed", value: "—" },
    { label: "Beneficiaries Reached", value: "—" },
    { label: "Active Vouchers", value: "—" },
  ];

  return (
    <div className="page">
      <h1>Transparency Dashboard</h1>
      <p>Real-time overview of all aid flows on the Stellar network.</p>
      <div className="stats-grid">
        {stats.map((s) => (
          <div key={s.label} className="stat-card">
            <span className="stat-value">{s.value}</span>
            <span className="stat-label">{s.label}</span>
          </div>
        ))}
      </div>
    </div>
  );
}
