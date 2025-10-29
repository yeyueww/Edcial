import * as z from "zod/mini"

export const UserRegister = z.object({
    email: z.email(),
    password: z.string(),
    username: z.string()
});
export type UserRegister = z.infer<typeof UserRegister>;

export const UserLogin = z.object({
    email: z.email(),
    password: z.string(),
});
export type UserLogin = z.infer<typeof UserLogin>;


const UserPubInfo = z.object({
    bio: z.string(),
    created_at: z.date(),
    pid: z.string(),
    username: z.string()
})

export class User {
    bio: string;
    readonly created_at: Date;
    readonly pid: string;
    readonly username: string;

    constructor(bio: string, created_at: Date, pid: string, username: string) {
        this.bio = bio;
        this.created_at = created_at;
        this.pid = pid;
        this.username = username;
    }
    static async fetch_user(endpoint: string, pid: string) {
        let resp = await fetch(endpoint + "/api/v1/get_user_pub_info/" + encodeURIComponent(pid));
        return UserPubInfo.parse(await resp.json());
    }
}
