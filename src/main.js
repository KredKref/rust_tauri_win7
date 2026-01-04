import { createApp } from "vue";
import App from "./App.vue";
import router from './router'
import JsonViewer from "vue3-json-viewer"
import "vue3-json-viewer/dist/vue3-json-viewer.css"
import ElementPlus from 'element-plus'
import 'element-plus/dist/index.css'


let app = createApp(App);
//注册路由
app.use(router)
// json查看
app.use(JsonViewer)
app.use(ElementPlus)
app.mount("#app");
