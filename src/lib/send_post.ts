import * as z from "zod/mini";
import axios from "axios";
import { posts_list } from "./fake";

export const create_post = z.object({
    tags: z.array(z.string()),
    text: z.string()
})
export type create_post = z.infer<typeof create_post>;


export async function send_create_post(endpoint: string, post_data: create_post): Promise<boolean> {
    if (endpoint == "EDICLOUD") {
        posts_list.push(post_data.text);
        return true;
    }

    try {
        let resp = await axios.post("/api/v1/post", post_data, { baseURL: endpoint, withCredentials: true })
        return resp.status == 200;
    } catch (err) {
        console.error(err)
    }
    return false;
}
