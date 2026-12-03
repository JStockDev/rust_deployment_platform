import NavBar from "./navBar"

export default function UserHomeLayout({children}: {children: React.ReactNode}) {
    return (
        <>
            <NavBar />
            <div className="h-20"></div>
            <main className="min-h-[calc(100svh-5rem)] flex flex-col justify-center items-center bg-black text-white">{children}</main>
        </>
    )
}