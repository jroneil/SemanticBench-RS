import type { Metadata } from "next";
import "./globals.css";
export const metadata: Metadata = {
  title: "SemanticBench-RS",
  description: "Local semantic and keyword search laboratory",
};
export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
