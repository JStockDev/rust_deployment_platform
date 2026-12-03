"use client"

import Image from "next/image";
import InvaderWhite from "@/public/invader_white.svg"
import { useRouter, useSearchParams } from "next/navigation";
import { useContext, useEffect } from "react";
import { UserProfileContext } from "@/src/auth/authProvider";

export default function LoginPage() {
  const router = useRouter()
  const params = useSearchParams()
  const { userProfile, setUserProfile } = useContext(UserProfileContext)

  useEffect(() => {
    if (userProfile) {
      router.push("/dashboard")
    }
  }, [userProfile, router])

  const oauthCode = params.get("code")
  const oauthState = params.get("state")

  useEffect(() => {
    if (oauthCode === null || oauthState === null) return

    const abort = new AbortController()

    async function handleRedirect() {
      try {
        const params = new URLSearchParams({
          code: oauthCode!,
          state: oauthState!,
        })

        const res = await fetch(`/api/auth/redirect?${params.toString()}`, {
          method: "GET",
          signal: abort.signal,
        })

        if (!res.ok) {
          throw new Error("OAuth redirect failed")
        }

        const data = await res.json()

        setUserProfile(data)

        // Handle response
      } catch (error) {
        if (error instanceof Error && error.name === "AbortError") return

        console.error(error)
      }
    }

    handleRedirect()

    return () => abort.abort()
  }, [oauthCode, oauthState, setUserProfile])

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
            <div className="font-extrabold">Please login</div>
            {
              oauthCode !== null && oauthState !== null ?
                <div className="text-center bg-black border-2 border-orange-600 text-white rounded-xl mt-4 p-3 w-1/2 font-bold text-3xl">Authentik</div> :
                <a href={`/api/auth/login`} className="block text-center bg-orange-600 text-white rounded-xl mt-4 p-3 w-1/2 font-bold text-3xl">Authentik</a>
            }
          </div>
        </div>
      </div>
    </div>
  );
}