import { invoke } from "@tauri-apps/api/core";

/**
 * 调用rust 接口 发消息
 * @param msg
 */
export  async function greet_msg(msg) {
    return await invoke("greet_msg", {jsonMsg: msg});
}

/**
 * 调用rust函数 获取返回内容
 * @param greetMsg
 * @returns {Promise<*>}
 */
export async function greet_content(greetMsg) {
    return await invoke("greet_content", {greetMsg: greetMsg});
}
