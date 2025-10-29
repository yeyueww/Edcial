import { useState, type RefObject } from "react"
import { UserRegister } from "../lib/user";

import axios from "axios";

export default function Register({ endpoint, exit }: { endpoint: RefObject<string>, exit: Function }) {

    const [user_name, setUserName] = useState("");
    const [user_email, setUserEmail] = useState("");
    const [user_password, setUserPaassword] = useState("");
    const [defibrillate, setDefibrillate] = useState(false);

    function handle_login() {
        setDefibrillate(true);
        const credential: UserRegister = { username: user_name, email: user_email, password: user_password };

        const auth_endpoint = endpoint.current + "/api/v1/new_user";
        axios.post(auth_endpoint, credential, { withCredentials: true }).then((resp) => {
            setDefibrillate(false);
            if (resp.status == 200) {
                alert("Register Success");
                exit();
            }
        }).catch(err => {
            setDefibrillate(false);
            if (err.response != undefined && err.response.status == 401) {
                alert("Incorrect credential");
            } else {
                alert(err);
            }
        })

    }

    return (<div className="fixed top-0 left-0 w-dvw h-dvh backdrop-brightness-50 z-20" onClick={() => { exit() }}>
        <div className="fixed top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 bg-stone-300 grid grid-cols-2 md:w-160 md:h-[50dvh] z-30" onClick={(e) => { e.stopPropagation() }}>
            <div className="relative text-black overflow-hidden z-30">
                <h1 className="font-hero text-6xl  top-1/2 absolute -translate-y-full ">EDCIAL</h1>
            </div>
            <div className="bg-stone-800 shadow-[-3px_0_2px_1px] shadow-stone-800 z-40 py-6 px-5">
                <h1 className="text-3xl font-mono mb-10">Register</h1>
                <div className="flex flex-col justify-left mb-5">
                    <p className="text-left w-fit">Username</p>
                    <input type="email" className="ring-3 ring-white rounded-md w-full h-6" name="user_name" value={user_name} onChange={(e) => { setUserName(e.target.value) }} />
                </div>
                <div className="flex flex-col justify-left mb-5">
                    <p className="text-left w-fit">Email</p>
                    <input type="email" className="ring-3 ring-white rounded-md w-full h-6" name="user_email" value={user_email} onChange={(e) => { setUserEmail(e.target.value) }} />
                </div>
                <div className="flex flex-col justify-left mb-10">
                    <p className="text-left w-fit">Password</p>
                    <input type="password" className="ring-3 ring-white rounded-md w-full h-6" name="user_password" value={user_password} onChange={(e) => { setUserPaassword(e.target.value) }} />
                </div>
                <button className="ring-3 ring-stone-200 rounded-md px-6 py-2" onClick={handle_login} disabled={defibrillate}>
                    Login!
                </button>
            </div>
        </div>

    </div >)
}
