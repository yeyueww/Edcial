import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/')({
    component: Index,
})

function Index() {
    return (
        <main className="">
            <div className="font-hero ">
                <h1 className="text-8xl animate-hero">EDICAL</h1>
                <h1 className="text-5xl">
                    跨校聯合社羣
                </h1>
            </div>
            <div className="w-full grid grid-cols-3 place-items-center px-23 mt-20">
                <a className="m-auto">增加聯邦</a>
                <a className="m-auto" href="/login">登入使用</a>
                <a className="m-auto">查看文檔</a>
            </div>
        </main>)
}
