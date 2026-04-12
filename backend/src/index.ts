import express from "express";
import cors from "cors";
import dotenv from "dotenv";
import campaignRoutes from "./routes/campaigns";
import voucherRoutes from "./routes/vouchers";

dotenv.config();

const app = express();
app.use(cors());
app.use(express.json());

app.get("/health", (_req, res) => res.json({ status: "ok" }));
app.use("/api/campaigns", campaignRoutes);
app.use("/api/vouchers", voucherRoutes);

const PORT = process.env.PORT || 3001;
app.listen(PORT, () => console.log(`AidFlow API running on port ${PORT}`));
