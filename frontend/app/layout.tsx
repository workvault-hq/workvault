import type { ReactNode } from "react";

export const metadata = {
  title: "WorkVault",
  description: "Milestone-based escrow marketplace on Stellar + Soroban"
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="en">
      <body style={{ fontFamily: "system-ui, sans-serif", margin: 0 }}>{children}</body>
    </html>
  );
}

