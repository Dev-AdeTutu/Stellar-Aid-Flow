import { Router } from "express";

const router = Router();

// GET /api/vouchers — list vouchers (stub)
router.get("/", async (_req, res) => {
  // TODO: query voucher contract
  res.json({ vouchers: [] });
});

// GET /api/vouchers/:id
router.get("/:id", async (req, res) => {
  const { id } = req.params;
  // TODO: call get_voucher(id) on voucher contract
  res.json({ id, message: "Voucher details coming soon" });
});

export default router;
