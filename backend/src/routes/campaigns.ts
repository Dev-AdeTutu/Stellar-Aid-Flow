import { Router } from "express";

const router = Router();

// GET /api/campaigns — list all campaigns (stub, wire to Soroban contract)
router.get("/", async (_req, res) => {
  // TODO: query Soroban contract for campaign list
  res.json({ campaigns: [] });
});

// GET /api/campaigns/:id
router.get("/:id", async (req, res) => {
  const { id } = req.params;
  // TODO: call get_campaign(id) on escrow contract
  res.json({ id, message: "Campaign details coming soon" });
});

export default router;
