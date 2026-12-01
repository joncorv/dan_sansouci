<script setup lang="ts">
import * as z from "zod";
import type { FormSubmitEvent, TableColumn } from "@nuxt/ui";

definePageMeta({
  layout: "admin",
  pageTransition: false,
});

useSeoMeta({
  title: "Slideshow | Admin",
  robots: "noindex, nofollow",
});

const { apiBase } = useRuntimeConfig().public;
const toast = useToast();

const { data: slides } = await useFetch<Slideshow[]>("/slideshow", {
  baseURL: apiBase,
  default: () => [],
});

const columns: TableColumn<Slideshow>[] = [
  { id: "order", header: "Order" },
  { accessorKey: "img_md", header: "Image" },
  { id: "actions", header: "Actions", meta: { class: { th: "text-right" } } },
];

const imageSchema = z.object({
  img: z.instanceof(File, { message: "Please choose an image." }),
});

type ImageSchema = z.output<typeof imageSchema>;

const isCreateOpen = ref(false);

const createState = reactive<Partial<ImageSchema>>({
  img: undefined,
});

async function onCreate(event: FormSubmitEvent<ImageSchema>) {
  const body = new FormData();
  body.append("idx", String(slides.value.length));
  body.append("img", event.data.img);

  try {
    slides.value = await $fetch<Slideshow[]>("/slideshow", {
      baseURL: apiBase,
      method: "POST",
      body,
    });
  } catch (error) {
    toast.add({
      title: "Could not add slide",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Slide added", color: "success" });
  createState.img = undefined;
  isCreateOpen.value = false;
}

const isReplaceOpen = ref(false);
const replacingSlide = ref<Slideshow>();

const replaceState = reactive<Partial<ImageSchema>>({
  img: undefined,
});

function openReplace(slide: Slideshow) {
  replacingSlide.value = slide;
  replaceState.img = undefined;
  isReplaceOpen.value = true;
}

async function onReplace(event: FormSubmitEvent<ImageSchema>) {
  if (!replacingSlide.value) {
    return;
  }

  const body = new FormData();
  body.append("img", event.data.img);

  try {
    slides.value = await $fetch<Slideshow[]>(`/slideshow/${replacingSlide.value.id}`, {
      baseURL: apiBase,
      method: "PATCH",
      body,
    });
  } catch (error) {
    toast.add({
      title: "Could not replace image",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Image replaced", color: "success" });
  isReplaceOpen.value = false;
}

const isDeleteOpen = ref(false);
const deletingSlide = ref<Slideshow>();

function openDelete(slide: Slideshow) {
  deletingSlide.value = slide;
  isDeleteOpen.value = true;
}

async function onDelete() {
  if (!deletingSlide.value) {
    return;
  }

  try {
    slides.value = await $fetch<Slideshow[]>(`/slideshow/${deletingSlide.value.id}`, {
      baseURL: apiBase,
      method: "DELETE",
    });
  } catch (error) {
    toast.add({
      title: "Could not delete slide",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Slide deleted", color: "success" });
  isDeleteOpen.value = false;
}

async function moveSlide(index: number, offset: -1 | 1) {
  const current = slides.value[index];
  const neighbour = slides.value[index + offset];
  if (!current || !neighbour) {
    return;
  }

  const reordered = slides.value
    .with(index, neighbour)
    .with(index + offset, current);

  try {
    slides.value = await $fetch<Slideshow[]>("/slideshow-sort", {
      baseURL: apiBase,
      method: "PATCH",
      body: reordered.map(slide => slide.id),
    });
  } catch (error) {
    toast.add({
      title: "Could not reorder slides",
      description: getErrorMessage(error),
      color: "error",
    });
  }
}
</script>

<template>
  <UDashboardPanel id="admin-slideshow">
    <template #header>
      <UDashboardNavbar title="Slideshow">
        <template #right>
          <USlideover v-model:open="isCreateOpen" title="New slide">
            <UButton label="New slide" icon="i-lucide-plus" />

            <template #body>
              <UForm
                :schema="imageSchema"
                :state="createState"
                class="space-y-4"
                @submit="onCreate"
              >
                <UFormField label="Image" name="img">
                  <UFileUpload
                    v-model="createState.img"
                    accept="image/*"
                    class="min-h-48 w-full"
                  />
                </UFormField>

                <UButton type="submit" label="Add slide" block />
              </UForm>
            </template>
          </USlideover>
        </template>
      </UDashboardNavbar>
    </template>

    <template #body>
      <UTable :data="slides" :columns="columns">
        <template #order-cell="{ row }">
          <div class="flex gap-1">
            <UButton
              icon="i-lucide-arrow-up"
              color="neutral"
              variant="subtle"
              :disabled="row.index === 0"
              :aria-label="`Move slide ${row.index + 1} up`"
              loading-auto
              @click="moveSlide(row.index, -1)"
            />
            <UButton
              icon="i-lucide-arrow-down"
              color="neutral"
              variant="subtle"
              :disabled="row.index === slides.length - 1"
              :aria-label="`Move slide ${row.index + 1} down`"
              loading-auto
              @click="moveSlide(row.index, 1)"
            />
          </div>
        </template>

        <template #img_md-cell="{ row }">
          <img
            :src="row.original.img_md"
            :alt="`Slide ${row.index + 1}`"
            class="h-12 w-20 rounded object-cover"
          >
        </template>

        <template #actions-cell="{ row }">
          <div class="flex justify-end gap-2">
            <UButton
              label="Replace"
              icon="i-lucide-image-up"
              color="neutral"
              variant="subtle"
              :aria-label="`Replace image for slide ${row.index + 1}`"
              @click="openReplace(row.original)"
            />
            <UButton
              label="Delete"
              icon="i-lucide-trash-2"
              color="error"
              variant="subtle"
              :aria-label="`Delete slide ${row.index + 1}`"
              @click="openDelete(row.original)"
            />
          </div>
        </template>
      </UTable>

      <USlideover v-model:open="isReplaceOpen" title="Replace image">
        <template #body>
          <UForm
            :schema="imageSchema"
            :state="replaceState"
            class="space-y-4"
            @submit="onReplace"
          >
            <UFormField label="Image" name="img">
              <img
                v-if="replacingSlide"
                :src="replacingSlide.img_md"
                alt="Current slide"
                class="mb-2 h-32 rounded object-cover"
              >
              <UFileUpload
                v-model="replaceState.img"
                accept="image/*"
                class="min-h-48 w-full"
              />
            </UFormField>

            <UButton type="submit" label="Replace image" block />
          </UForm>
        </template>
      </USlideover>

      <UModal
        v-model:open="isDeleteOpen"
        title="Delete slide?"
        :ui="{ footer: 'justify-end' }"
      >
        <template #body>
          <img
            v-if="deletingSlide"
            :src="deletingSlide.img_md"
            alt="Slide to delete"
            class="mb-4 h-32 rounded object-cover"
          >
          <p>This will permanently remove this slide from the landing page. This can't be undone.</p>
        </template>

        <template #footer>
          <UButton
            label="Cancel"
            color="neutral"
            variant="subtle"
            @click="isDeleteOpen = false"
          />
          <UButton
            label="Delete"
            color="error"
            loading-auto
            @click="onDelete"
          />
        </template>
      </UModal>
    </template>
  </UDashboardPanel>
</template>
