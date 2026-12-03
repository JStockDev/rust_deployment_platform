import { cookies } from "next/headers";

import AuthProvider, { UserProfile } from "./authProvider";

async function getUser(): Promise<UserProfile | undefined> {
    const store = await cookies()

    const res = await fetch("http://127.0.0.1:3000/api/whoami", {
        headers: {
            Cookie: store.toString(),
        },
    });

    if (!res.ok) {
        console.log(res)
        return;
    }

    const data: UserProfile = await res.json();
    return data;
}

export default async function AuthSSR({ children }: { children: React.ReactNode }) {
    const user = await getUser()

    return (
        <AuthProvider userProfile={user}>
            {children}
        </AuthProvider>
    )
}