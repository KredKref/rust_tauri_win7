import {listen} from "@tauri-apps/api/event";

/**
 * 监听后端消息 （多次调用会注册多个监听器，每个监听器都会收到相同消息）
 * @param msgCall
 */
function listenBackendMsg(msgCall) {

    listen('BACKEND_MSG', (event) => {
        const data = event.payload
        msgCall(data)
    }).then((unlistenFn) => {
        // 这里的 unlistenFn 是一个函数，调用它即可停止监听
        console.log("监听 'BACKEND_MSG' 成功");

        // 如果你需要在组件卸载时关闭监听，可以将 unlistenFn 保存起来
        // window.myUnlisten = unlistenFn;
    })
        .catch((err) => {
            console.error("监听失败:", err);
        });
}

export default listenBackendMsg