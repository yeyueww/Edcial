import axios from "axios";
import * as z from "zod/mini"
import { posts_list } from "./fake";


export type Filter = {
    text: string
    value: string
}
const query_limit = 10;

const query_body = z.object({
    limit: z.number(),
    time_before: z.date()
})
type query_body = z.infer<typeof query_body>;

export const query_response = z.object({
    heart: z.number(),
    post_at: z.string(),
    tags: z.array(z.string()),
    text: z.string(),
    user_name: z.string(),
    user_pid: z.string(),
    post_id: z.number()
})
export type query_response = z.infer<typeof query_response>

export async function QueryPost(filter: string, endpoint: string, cursor?: Date): Promise<Array<query_response>> {
    let unbounded_cursor = cursor ? cursor : new Date();
    let request_path = ""
    switch (filter) {
        case "latest":
            request_path = "/api/v1/get_posts"
            break;
        case "popular":
            request_path = "/api/v1/get_popular_posts"
            break;
        case "personal":
            request_path = "/api/v1/get_personal_posts"
            break;
        case "liked":
            request_path = "/api/v1/get_liked_posts"
            break;
        case "liked_comment":
            request_path = "/api/v1/get_liked_comment"
            break;
        default:
            break;
    }
    if (endpoint == "EDICLOUD") {
        return posts_list.map((e, i) => {
            let resp: query_response = { text: e, tags: [], user_pid: "11", user_name: "test", post_id: i, heart: 0, post_at: Date() }
            return resp
        })
    }
    let query: query_body = { limit: query_limit, time_before: unbounded_cursor };
    let result: query_response[] = [];
    if (request_path.length > 0) {
        let resp = await axios.get(request_path, { baseURL: endpoint, params: query, withCredentials: true });
        if (resp.status == 200) {
            if (Array.isArray(resp.data)) {
                resp.data.forEach(post => {
                    result.push(query_response.parse(post))
                })
            }
        }
    }
    return result;
}
