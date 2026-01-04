<template>
  <div>
    <div class="controls">
      <button @click="setMode('editing')">Edit</button>
      <button @click="setMode('suggesting')">Review</button>
      <button @click="setMode('viewing')">View</button>
      <button @click="exportFinal">Export Final</button>
    </div>
    <div id="superdoc-toolbar"></div>
    <div class="superdoc-editor">
      <div ref="editor" class="editor-container" />
    </div>

  </div>
</template>

<script setup>
/*
npm install @harbour-enterprises/superdoc
npm install yjs --save

* */
import { ref, onMounted } from 'vue';
import { SuperDoc } from '@harbour-enterprises/superdoc';
import '@harbour-enterprises/superdoc/style.css';

// 定义组件属性
const props = defineProps({
  document: [String, File],
  user: Object
});

const emit = defineEmits(['ready', 'update']);

const editor = ref(null);
let superdoc = null;

onMounted(() => {
  superdoc = new SuperDoc({
    selector: editor.value,
    document: props.document,
    toolbar: "#superdoc-toolbar",
    documentMode: 'editing', //viewing  editing
    pagination: false, //分页
    rulers: true,
    pageSpacing: 1,
    user: props.user,
    onReady: () => emit('ready'),
    onEditorUpdate: () => emit('update')
  });
});

const setMode = (mode) => superdoc?.setDocumentMode(mode);

const exportFinal = async () => {
  await superdoc?.export({ isFinalDoc: true });
};
</script>

<style scoped>
.superdoc-editor{
  height: 100%;        /* 父容器占满视口 */
  overflow-y: auto;    /* 超出时出现垂直滚动条 */
  border: 1px solid #ccc;
  box-sizing: border-box;
  display: flex;
  justify-content: center; /* 水平居中 */
}
.editor-container {
  height: 700px;
  border: 1px solid #e2e8f0;
}
.controls {
  padding: 1rem;
  display: flex;
  gap: 0.5rem;
}
</style>
