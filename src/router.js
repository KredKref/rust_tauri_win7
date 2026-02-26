import { createRouter, createWebHistory } from "vue-router";
import LlmChat from "./LlmChat.vue";
import JsonViewer from "./JsonViewer.vue";
import Base64 from "./Base64.vue";
import UrlEncode from "./UrlEncode.vue";
import NowTime from "./NowTime.vue";
import Home from "./Home.vue";
import SuperDoc from "./SuperDoc.vue";
import Embed from "./Embed.vue";
import Ocr from "./Ocr.vue";
import ExtractText from "./ExtractText.vue";
import EmbedWord from "./EmbedWord.vue";
import DataAnalysis from "./DataAnalysis.vue";
const MainContainer = () => import("./MainContainer.vue");

// 定义路由
const routes = [
  {
    path: "/",
    component: MainContainer, // MainContainer 是外层 Layout
    children: [
      {
        path: "",
        name: "Home",
        component: Home,
        meta: {
          title: "Home",
        },
      },
      {
        path: "LlmChat",
        name: "LlmChat",
        component: LlmChat,
        meta: {
          title: "LlmChat",
        },
      },
      {
        path: "JsonViewer",
        name: "JsonViewer",
        component: JsonViewer,
        meta: {
          title: "JsonViewer",
        },
      },
      {
        path: "Base64",
        name: "Base64",
        component: Base64,
        meta: {
          title: "Base64",
        },
      },
      {
        path: "UrlEncode",
        name: "UrlEncode",
        component: UrlEncode,
        meta: {
          title: "UrlEncode",
        },
      },
      {
        path: "NowTime",
        name: "NowTime",
        component: NowTime,
        meta: {
          title: "NowTime",
        },
      },
      {
        path: "SuperDoc",
        name: "SuperDoc",
        component: SuperDoc,
        meta: {
          title: "SuperDoc",
        },
      },
      {
        path: "embed",
        name: "Embed",
        component: Embed,
        meta: {
          title: "Embed",
        },
      },
      {
        path: "ocr",
        name: "ocr",
        component: Ocr,
        meta: {
          title: "ocr",
        },
      },
      {
        path: "extractText",
        name: "ExtractText",
        component: ExtractText,
        meta: {
          title: "ExtractText",
        },
      },{
        path: "dataAnalysis",
        name: "DataAnalysis",
        component: DataAnalysis,
        meta: {
          title: "DataAnalysis",
        },
      },
    ],
  },
  {
    path: "/embedWord",
    component: EmbedWord,
  },
];

// 创建路由实例
const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes,
});

export default router;
