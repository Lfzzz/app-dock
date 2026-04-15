<script setup lang="ts">
import { ref } from "vue";
import { useSortable } from "@dnd-kit/vue/sortable";

const props = defineProps<{
  id: string;
  index: number;
}>();

const element = ref<HTMLElement | null>(null);

useSortable({
  id: props.id,
  index: props.index,
  element,
});
</script>

<template>
  <div ref="element">
    <slot />
  </div>
</template>
