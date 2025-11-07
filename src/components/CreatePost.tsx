import { useState } from 'react'
import { create_post, send_create_post } from "../lib/send_post"
export default function CreatePost({ endpoint, reload_cb }: { endpoint: string, reload_cb: Function }) {
    let [postbody, setPostBody] = useState("");
    let [defibirillate, setDefibrillate] = useState(false);
    return (
        <div className='absolute bottom-3 left-3 w-6/10 flex justify-left pl-6 flex-col gap-3'>
            <textarea className='w-full h-60 bg-stone-800 rounded-md border-2 border-white px-1' value={postbody} onChange={(e) => { setPostBody(e.target.value) }} />
            <button className="w-full ring-2 ring-white bg-sky-300 rounded-md" onClick={() => {
                let body: create_post = { text: postbody, tags: [] }
                setDefibrillate(true)
                send_create_post(endpoint, body).then(() => {
                    alert("Post sent")
                    setPostBody("");
                    reload_cb();
                    setDefibrillate(false);
                }).catch(err => {
                    alert(err)
                    setDefibrillate(false);
                })
            }}
                disabled={defibirillate}
            >Send</button>

        </div>
    )
}
