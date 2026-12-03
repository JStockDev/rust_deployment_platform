"use client"

import { useEffect, useState } from "react";
import Image from "next/image";
import InvaderWhite from "@/public/invader_white.svg"
import Link from "next/link";

export default function NavBar() {
    const [trayOpen, setTrayOpen] = useState(false)

    useEffect(() => {
        if (trayOpen) {
            document.body.style.overflow = "hidden";
        } else {
            document.body.style.overflow = "";
        }

        return () => {
            document.body.style.overflow = "";
        };
    }, [trayOpen]);

    return (
        <>
            <header className="w-full h-20 fixed bg-black border-b-2 border-neutral-800 flex justify-center items-center">
                <div className="h-full flex-1 flex items-center">
                    <Link href={"/"} className="ml-2 h-full aspect-square p-2">
                        <div className="h-full aspect-square relative">
                            <Image src={InvaderWhite} alt="Invader Icon" fill></Image>
                        </div>
                    </Link>
                </div>
                <div className="flex-1 h-full flex flex-row-reverse items-center">
                    <button onClick={() => setTrayOpen(a => !a)} className="h-full aspect-square p-5">
                        <div className="h-full aspect-square bg-white"></div>
                    </button>
                </div>
            </header>

            {trayOpen && (
                <div className="fixed top-20 h-[calc(100svh-5rem)] w-screen flex flex-colitems-center bg-black text-white">
                    <div className="w-full p-5 flex flex-col">
                        <button className="w-full my-2 p-2 text-3xl rounded-xl border-2 border-neutral-800">Home</button>
                        <button className="w-full my-2 p-2 text-3xl rounded-xl border-2 border-neutral-800">About</button>
                        <button className="w-full my-2 p-2 text-3xl rounded-xl border-2 border-neutral-800">Login</button>

                    </div>
                </div>
            )}
        </>
    )
}