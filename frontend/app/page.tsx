"use client";

import { useCallback, useMemo, useState } from "react";
import { getPublicKey, isAllowed, isConnected } from "@stellar/freighter-api";

export default function HomePage() {
  const [status, setStatus] = useState<string>("disconnected");
  const [publicKey, setPublicKey] = useState<string | null>(null);

  const shortKey = useMemo(() => {
    if (!publicKey) return null;
    return `${publicKey.slice(0, 6)}…${publicKey.slice(-6)}`;
  }, [publicKey]);

  const connect = useCallback(async () => {
    setStatus("checking");
    const connected = await isConnected();
    const allowed = await isAllowed();
    if (!connected || !allowed) {
      setStatus("freighter_not_ready");
      return;
    }
    const pk = await getPublicKey();
    setPublicKey(pk);
    setStatus("connected");
  }, []);

  return (
    <main style={{ padding: 24, maxWidth: 900, margin: "0 auto" }}>
      <h1 style={{ marginTop: 0 }}>WorkVault</h1>
      <p>Milestone-based escrow marketplace on Stellar + Soroban.</p>

      <section style={{ border: "1px solid #e5e7eb", borderRadius: 12, padding: 16 }}>
        <h2 style={{ marginTop: 0, fontSize: 16 }}>Wallet</h2>
        <p style={{ margin: "8px 0" }}>
          Status: <code>{status}</code>
        </p>
        <p style={{ margin: "8px 0" }}>
          Public Key: <code>{shortKey ?? "—"}</code>
        </p>
        <button
          onClick={connect}
          style={{
            padding: "10px 14px",
            borderRadius: 10,
            border: "1px solid #111827",
            background: "#111827",
            color: "white",
            cursor: "pointer"
          }}
        >
          Connect Freighter
        </button>
        {status === "freighter_not_ready" ? (
          <p style={{ marginTop: 12 }}>
            Freighter not connected/allowed yet. Open Freighter and allow this site.
          </p>
        ) : null}
      </section>
    </main>
  );
}

