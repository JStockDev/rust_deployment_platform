import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import { Suspense } from "react";

import "./globals.css";
import AuthSSR from "../auth/authSSR";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: "JStock.TP",
  description: "My degree project",
};

export default function RootLayout({ children }: LayoutProps<"/">) {

  return (
    <html
      lang="en"
      className={`${geistSans.variable} ${geistMono.variable} h-full antialiased`}
    >
      <head>
        <link rel="icon" href="/icon.svg" sizes="any" />
      </head>

      <body className="min-h-full flex flex-col bg-black text-white">
        <Suspense fallback={<div></div>}>
          <AuthSSR>
            {children}
          </AuthSSR>
        </Suspense>
      </body>
    </html>
  );
}
