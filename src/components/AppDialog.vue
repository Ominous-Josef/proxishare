<script setup lang="ts">
/**
 * A modal dialog on wide windows and a bottom sheet below 640px, built on the
 * native <dialog>: the page behind is inert, Tab stays inside, and screen
 * readers announce it. Focus returns to where it was when it closes.
 *
 * The parent owns `open` and decides what closing means; this only asks via
 * `close`. `closeOn` limits which gestures ask:
 * - "anywhere": Escape or a click outside (nothing is lost by closing)
 * - "escape": Escape only (closing tells the other device, so a stray click
 *   outside shouldn't)
 * - "never": only the dialog's own buttons (e.g. an incoming file, where a
 *   stray key press must not throw the transfer away)
 */
import { nextTick, onBeforeUnmount, onMounted, ref, useId, watch, type Component } from "vue";

export type DialogCloseOn = "anywhere" | "escape" | "never";
export type DialogTone = "primary" | "secondary";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    description?: string;
    icon?: Component;
    tone?: DialogTone;
    closeOn?: DialogCloseOn;
  }>(),
  { description: undefined, icon: undefined, tone: "primary", closeOn: "anywhere" },
);

const emit = defineEmits<{ (e: "close"): void }>();

const dialog = ref<HTMLDialogElement | null>(null);
const titleId = useId();
const descriptionId = `${titleId}-description`;
let returnFocusTo: HTMLElement | null = null;

const show = () => {
  const el = dialog.value;
  if (!el || el.open) return;
  returnFocusTo = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  el.showModal();
};

const hide = () => {
  const el = dialog.value;
  if (!el?.open) return;
  el.close();
  // The element that opened it may be gone (e.g. a list that re-rendered).
  if (returnFocusTo?.isConnected) returnFocusTo.focus();
  returnFocusTo = null;
};

watch(
  () => props.open,
  async (open) => {
    await nextTick();
    if (open) show();
    else hide();
  },
);
onMounted(() => props.open && show());
onBeforeUnmount(hide);

// Escape fires "cancel". Keep the dialog open and let the parent decide.
const onCancel = (event: Event) => {
  event.preventDefault();
  if (props.closeOn !== "never") emit("close");
};

// Some browsers close anyway on a repeated Escape. Re-open if the parent
// still wants it open and Escape isn't allowed to close it.
const onNativeClose = () => {
  if (!props.open) return;
  if (props.closeOn === "never") dialog.value?.showModal();
  else emit("close");
};

// A click outside lands on the <dialog> itself (it has no padding; the
// panel fills it). Track the press too, so selecting text in an input and
// releasing outside doesn't count as a click outside.
let pressedOutside = false;
const onPointerDown = (event: PointerEvent) => {
  pressedOutside = event.target === dialog.value;
};
const onClick = (event: MouseEvent) => {
  if (pressedOutside && event.target === dialog.value && props.closeOn === "anywhere") emit("close");
  pressedOutside = false;
};

const toneClasses: Record<DialogTone, string> = {
  primary: "bg-primary/14 text-primary",
  secondary: "bg-secondary/14 text-secondary",
};
</script>

<template>
  <dialog
    ref="dialog"
    class="app-dialog m-0 mt-auto max-h-[92dvh] w-full max-w-none overflow-hidden rounded-t-[28px] border-t border-surface-container-highest bg-surface-container p-0 text-on-surface shadow-2xl backdrop:bg-black/60 backdrop:backdrop-blur-sm sm:m-auto sm:max-h-[calc(100dvh-4rem)] sm:max-w-[460px] sm:rounded-3xl sm:border"
    :aria-labelledby="titleId"
    :aria-describedby="description ? descriptionId : undefined"
    @cancel="onCancel"
    @close="onNativeClose"
    @pointerdown="onPointerDown"
    @click="onClick"
  >
    <div
      v-if="open"
      class="flex max-h-[inherit] flex-col gap-5 px-6 pt-3 pb-[max(1.75rem,env(safe-area-inset-bottom))] sm:p-7"
    >
      <!-- Sheet handle: decoration only, the sheet doesn't drag. -->
      <div class="h-1 w-9 shrink-0 self-center rounded-full bg-outline-variant sm:hidden" aria-hidden="true"></div>

      <header class="flex shrink-0 items-start gap-3.5">
        <span
          v-if="icon"
          class="flex h-12 w-12 shrink-0 items-center justify-center rounded-full"
          :class="toneClasses[tone]"
          aria-hidden="true"
        >
          <component :is="icon" class="h-[22px] w-[22px]" />
        </span>
        <div class="flex min-w-0 flex-1 flex-col gap-1.5">
          <h2 :id="titleId" class="text-headline-sm font-headline-sm [overflow-wrap:anywhere]">{{ title }}</h2>
          <p v-if="description" :id="descriptionId" class="text-body-md text-on-surface-variant">{{ description }}</p>
        </div>
      </header>

      <!-- Scrolls when the content is taller than the window; the buttons stay put. -->
      <div v-if="$slots.default" class="-mx-1 flex min-h-0 flex-col gap-4 overflow-y-auto px-1">
        <slot />
      </div>

      <footer v-if="$slots.actions" class="flex shrink-0 flex-wrap justify-end gap-2.5 [&>*]:flex-[1_1_auto] sm:[&>*]:flex-none">
        <slot name="actions" />
      </footer>
    </div>
  </dialog>
</template>

<style scoped>
/* Fade and rise in. Closing is instant: animating a closing <dialog>
   needs features the Linux webview doesn't have yet. */
.app-dialog[open] {
  animation: dialog-in 180ms ease-out;
}
.app-dialog[open]::backdrop {
  animation: backdrop-in 180ms ease-out;
}
@keyframes dialog-in {
  from {
    opacity: 0;
    transform: translateY(12px);
  }
}
@keyframes backdrop-in {
  from {
    opacity: 0;
  }
}
@media (prefers-reduced-motion: reduce) {
  .app-dialog[open],
  .app-dialog[open]::backdrop {
    animation: none;
  }
}
</style>
