import { createFileRoute } from '@tanstack/react-router'
import { useEffect } from 'react'
import * as z from "zod/mini"
import defimg from "../assets/react.svg"


const server_list = "https://edcial.org/server-list.json"
const server_list_schema = z.object({
    "server-list": z.array(z.string()),
})
const fetch_servers = async () => {
    let servers: string[] = [];
    let resp = await fetch(server_list, { mode: "cors" });
    let resp_json = await resp.json()
    if (resp.ok && resp_json) {
        servers = server_list_schema.parse(resp_json)['server-list']
    }
    servers = ["EDICLOUD"]
    return servers;
}

// Note the trailing slash, which is used to target index routes
export const Route = createFileRoute('/login')({
    component: PostsIndexComponent,
    loader: fetch_servers
})


function Server({ name, img }: { name: string, img?: string }) {
    function redirect() {
        console.log(name);
        window.location.assign(encodeURI("/chat/" + encodeURIComponent(name)));
    }
    return (<div className='flex flex-row h-15 items-center px-5 py-10 hover:bg-slate-950' onClick={redirect}>
        <div className='h-13 w-16 box-content rounded-full'>
            <img src={img ? img : defimg} className='h-full w-full object-fill object-top rounded-full' />
        </div>
        <p className='w-full text-center'>{name}</p>
    </div>)
}

function PostsIndexComponent() {
    const servers = Route.useLoaderData();

    return (<main className='flex flex-col h-[80dvh] lg:w-80 backdrop-brightness-75 shadow-slate-100/30 shadow-lg rounded-lg gap-3 px-10  divide-y-3 divide-white'>
        {servers.map((srv, id) => (<Server name={srv} key={id} />))}
    </main>)
}

