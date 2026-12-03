"use client";

import { useContext } from "react";
import { UserProfile, UserProfileContext } from "./authProvider";

export default function useAuth(): UserProfile | undefined {
    const { userProfile, } = useContext(UserProfileContext);
    return userProfile;
}