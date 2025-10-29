import { createRootRoute, Link, Outlet } from '@tanstack/react-router'
import { TanStackRouterDevtools } from '@tanstack/react-router-devtools'
import '../App.css'
import axios from 'axios'

// <div className="p-2 flex gap-2">
//     <Link to="/" className="[&.active]:font-bold">
//         Home
//     </Link>{' '}
//     <Link to="/about" className="[&.active]:font-bold">
//         About
//     </Link>
// </div>
// <hr />
const RootLayout = () => (
    <>
        <Outlet />
    </>
)
//<TanStackRouterDevtools />
axios.defaults.withCredentials = true
export const Route = createRootRoute({ component: RootLayout })
