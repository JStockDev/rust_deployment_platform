"use client"
import { createContext, Dispatch, SetStateAction, useState } from "react"

export const UserProfileContext = createContext<{ userProfile: UserProfile | undefined; setUserProfile: Dispatch<SetStateAction<UserProfile | undefined>>; }>({ userProfile: undefined, setUserProfile: () => { } })

export default function AuthProvider({
    children, 
    userProfile
}: {
    children: React.ReactNode, 
    userProfile: UserProfile | undefined
}) {
    const [userProfileState, setUserProfileState] = useState<UserProfile | undefined>(userProfile)

    return (
        <UserProfileContext value={{ userProfile: userProfileState, setUserProfile: setUserProfileState }}>
            {children}
        </UserProfileContext>
    )
}

export interface UserProfile {
    name: string,
    given_name: string,
    email: string,
    profile_picture: string
}