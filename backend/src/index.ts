import cors from "cors";
import "dotenv/config";
import express from "express";

import { healthRouter } from "./routes/health.js";

const app = express();
app.use(cors());
app.use(express.json({ limit: "1mb" }));

app.get("/", (_req, res) => res.json({ name: "workvault-backend", ok: true }));
app.use("/health", healthRouter);

const port = Number(process.env.PORT ?? 4000);
app.listen(port, () => {
  // eslint-disable-next-line no-console
  console.log(`[workvault-backend] listening on :${port}`);
});

