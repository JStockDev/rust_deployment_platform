"use client"

import Image from "next/image";
import InvaderWhite from "@/public/invader_white.svg"
import useAuth from "../auth/useAuth";
import Link from "next/link";

export default function Home() {
  const userProfile = useAuth()


  return (
    <div className="flex-1 flex flex-col text-4xl">
      <header className="w-full h-20 bg-black flex justify-center items-center">
        <div className="h-full flex-1 flex items-center">
          <button className="ml-2 h-full aspect-square p-2">
            <div className="h-full aspect-square relative">
              <Image src={InvaderWhite} alt="Invader Icon" fill></Image>
            </div>
          </button>
        </div>
      </header>

      <div className="flex-1 flex flex-col items-center">
        <div className="w-full p-2">
          <div className="w-full p-4 rounded-2xl bg-neutral-900 flex flex-col items-center">
            <div className="font-extrabold">Welcome {userProfile && userProfile.given_name}</div>
            <Link href={`/login`} className="block text-center bg-white text-black rounded-xl mt-4 p-2 w-1/2 font-bold">Login</Link>
          </div>
        </div>
      </div>
    </div>
  );
}
