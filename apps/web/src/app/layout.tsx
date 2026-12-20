import type { Metadata } from "next";
import "../styles/globals.css";

export const metadata: Metadata = {
  title: "TradeBridge — India–EU Cross-Border Trade Workspace",
  description:
    "Prepare, understand, document, and manage India–EU trade starting with textiles, apparel, and home furnishings.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className="min-h-screen bg-slate-50 text-slate-900 antialiased">
        {children}
      </body>
    </html>
  );
}
