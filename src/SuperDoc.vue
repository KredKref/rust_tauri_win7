<template>
  <img src="./assets/vue.svg" class="logo vue" alt="Vue logo" />
  <div>
    <input
        type="file"
        accept=".docx"
        @change="handleFile"
    >
    <DocEditor
        v-if="file"
        :document="file"
        :user="{ name: 'Vue User', email: 'user@company.com' }"
    />
  </div>
</template>

<script setup>
import { ref } from 'vue';
import DocEditor from './DocEditor.vue';

// const file = ref("/sample.docx");
const file = ref();

const handleFile = (event) => {
  file.value = event.target.files[0];
};
</script>