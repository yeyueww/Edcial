import { createFileRoute } from '@tanstack/react-router'
import { Activity, useEffect, useRef, useState } from 'react';
import Login from '../components/Login';
import Register from '../components/Register';
import axios from 'axios';
import "../App.css"
import { query_response, QueryPost, type Filter } from "../lib/post_query"
import CreatePost from '../components/CreatePost';

export const Route = createFileRoute('/chat/$channel')({
    component: RouteComponent,
})

axios.defaults.withCredentials = true
const login_check = async (endpoint: string) => {
    let resp = await axios.get("/api/v1/login_state", { withCredentials: true, baseURL: endpoint });
    return resp.status == 200;
}

const public_filter: Filter[] = [
    {
        text: "Latest",
        value: "latest"
    },
    {
        text: "Popular",
        value: "popular"
    },
];
const personal_filter: Filter[] = [
    {
        text: "Personal",
        value: "personal"
    },
    {
        text: "Liked",
        value: "liked"
    },
    {
        text: "Liked Comment",
        value: "liked_comment"
    },
]

function RouteComponent() {
    const { channel } = Route.useParams();
    const endpoint = useRef(decodeURIComponent(channel));

    const [account_stat, setAccountStat] = useState(false);
    const [showLogin, setShowLogin] = useState(false);
    const [showRegister, setShowRegister] = useState(false);

    const [selectedFilter, setSelectedFilter] = useState("latest");
    let [filters, setFilters] = useState<Filter[]>(public_filter)
    const [posts, setPosts] = useState<query_response[]>();


    useEffect(() => {
        console.log(endpoint);
        login_check(endpoint.current).then(login_ck => {
            setAccountStat(login_ck);
        })
    }, [endpoint])

    useEffect(() => {
        if (account_stat) {
            setFilters(filters.concat(personal_filter));
        }
    }, [account_stat])

    const reload_page = () => {
        QueryPost(selectedFilter, endpoint.current).then((resp) => {
            setPosts(resp);
        })
    }

    useEffect(() => {
        reload_page()
    }, [selectedFilter])


    return <div className='w-dvw h-dvh'>
        <Activity mode={showLogin ? "visible" : "hidden"}>
            <Login endpoint={endpoint} exit={() => { setShowLogin(false) }} login_success={() => { setAccountStat(true) }} />
        </Activity>
        <Activity mode={showRegister ? "visible" : "hidden"}>
            <Register endpoint={endpoint} exit={() => { setShowRegister(false) }} />
        </Activity>


        <header className='fixed top-0 w-full relative py-3 h-15 items-center'>
            <div className='fixed left-10'>
                <h1 className='text-2xl font-hero'>{decodeURIComponent(channel)}</h1>
            </div>
        </header>
        <div className='w-dvw h-[calc(100dvh-var(--spacing)*15)]  box-border grid ' style={{ gridTemplateColumns: "3fr 9fr" }}>
            <div className='relative h-full'>
                <div className='absolute left-5 top-6 flex flex-row flex-wrap h-max gap-3'>
                    {filters.map((filter, i) =>
                        <label className='filter_tag break-keep' key={i}>
                            <input type="radio" name="filter" value={filter.value} className='sr-only' checked={selectedFilter == filter.value} onChange={() => { setSelectedFilter(filter.value) }} />
                            {filter.text}
                        </label >
                    )}
                </div>
                <Activity mode={account_stat ? "visible" : "hidden"}>
                    <CreatePost endpoint={endpoint.current} key={0} reload_cb={reload_page} />
                </Activity>

                <Activity mode={account_stat ? "hidden" : "visible"}>
                    <div className='absolute left-5 bottom-3 flex flex-row gap-5 my-auto'>
                        <button onClick={() => { setShowLogin(true) }}>Login</button>
                        <button onClick={() => { setShowRegister(true) }}>Register</button>
                    </div>
                </Activity>
            </div>

            <div className=' overflow-y-scroll  h-full'>
                <div className='h-fit w-full flex flex-col gap-5 justify-center'>
                    {posts && posts.map(post => <div className='w-100 relative min-h-30 border-3 border-stone-600 rounded-md mx-auto' key={post.post_id}>
                        <span className='absolute left-3 h-6 py-2'>{post.user_name}</span>
                        <p className='absolute text-lg bottom-0 h-fit min-h-25 pt-6 w-full text-left pl-10'>
                            {post.text}
                        </p>

                    </div>)}
                </div>

            </div>
        </div>
    </div>
}
