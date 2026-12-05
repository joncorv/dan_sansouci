<script setup lang="ts">
import * as z from "zod";
import type { FormSubmitEvent, TableColumn } from "@nuxt/ui";
import { moveArrayElement, useSortable } from "@vueuse/integrations/useSortable";

definePageMeta({
  layout: "admin",
  pageTransition: false,
});

const route = useRoute();
const categoryId = String(route.params.category_id);
const { $api } = useNuxtApp();
const toast = useToast();

const [{ data: categories }, { data: paintings }] = await Promise.all([
  useFetch<Category[]>("/admin/category", {
    $fetch: $api,
    default: () => [],
  }),
  useFetch<Painting[]>(`/admin/paintings/${categoryId}`, {
    $fetch: $api,
    default: () => [],
  }),
]);

const category = categories.value.find(
  (item) => item.category_id === categoryId,
);

if (!category) {
  throw createError({
    statusCode: 404,
    statusMessage: "Category not found",
    fatal: true,
  });
}

useSeoMeta({
  title: `${category.name} | Admin`,
  robots: "noindex, nofollow",
});

const columns: TableColumn<Painting>[] = [
  { id: "order", meta: { class: { th: "pe-2", td: "pe-2" } } },
  {
    accessorKey: "img_md",
    header: "Image",
    meta: { class: { th: "ps-2", td: "ps-2" } },
  },
  { accessorKey: "name", header: "Name", meta: { class: { th: "w-1/3" } } },
  { accessorKey: "medium", header: "Medium", meta: { class: { th: "w-1/3" } } },
  {
    accessorKey: "dimensions",
    header: "Dimensions",
    meta: { class: { th: "w-1/3" } },
  },
  { id: "actions", header: "Actions", meta: { class: { th: "text-right" } } },
];

const isCreateOpen = ref(false);

const createSchema = z.object({
  name: z.string("Please enter a name.").trim().min(1, "Please enter a name."),
  medium: z.string().trim().optional(),
  dimensions: z.string().trim().optional(),
  img: z.instanceof(File, { message: "Please choose an image." }),
});

type CreateSchema = z.output<typeof createSchema>;

const createState = reactive<Partial<CreateSchema>>({
  name: undefined,
  medium: undefined,
  dimensions: undefined,
  img: undefined,
});

async function onCreate(event: FormSubmitEvent<CreateSchema>) {
  const body = new FormData();
  body.append("name", event.data.name);
  if (event.data.medium) {
    body.append("medium", event.data.medium);
  }
  if (event.data.dimensions) {
    body.append("dimensions", event.data.dimensions);
  }
  body.append("idx", String(paintings.value.length));
  body.append("img", event.data.img);

  try {
    paintings.value = await $api<Painting[]>(`/admin/paintings/${categoryId}`, {
      method: "POST",
      body,
    });
  } catch (error) {
    toast.add({
      title: "Could not create painting",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Painting created", color: "success" });
  createState.name = undefined;
  createState.medium = undefined;
  createState.dimensions = undefined;
  createState.img = undefined;
  isCreateOpen.value = false;
}

const isEditOpen = ref(false);
const editingPainting = ref<Painting>();

const editSchema = z.object({
  name: z.string("Please enter a name.").trim().min(1, "Please enter a name."),
  medium: z.string().trim().optional(),
  dimensions: z.string().trim().optional(),
  img: z.instanceof(File, { message: "Please choose an image." }).optional(),
});

type EditSchema = z.output<typeof editSchema>;

const editState = reactive<Partial<EditSchema>>({
  name: undefined,
  medium: undefined,
  dimensions: undefined,
  img: undefined,
});

function openEdit(painting: Painting) {
  editingPainting.value = painting;
  editState.name = painting.name;
  editState.medium = painting.medium ?? undefined;
  editState.dimensions = painting.dimensions ?? undefined;
  editState.img = undefined;
  isEditOpen.value = true;
}

async function onEdit(event: FormSubmitEvent<EditSchema>) {
  if (!editingPainting.value) {
    return;
  }

  const body = new FormData();
  body.append("name", event.data.name);
  body.append("medium", event.data.medium ?? "");
  body.append("dimensions", event.data.dimensions ?? "");
  if (event.data.img) {
    body.append("img", event.data.img);
  }

  try {
    paintings.value = await $api<Painting[]>(
      `/admin/painting/${categoryId}/${editingPainting.value.id}`,
      {
        method: "PATCH",
        body,
      },
    );
  } catch (error) {
    toast.add({
      title: "Could not update painting",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Painting updated", color: "success" });
  isEditOpen.value = false;
}

const isDeleteOpen = ref(false);
const deletingPainting = ref<Painting>();

function openDelete(painting: Painting) {
  deletingPainting.value = painting;
  isDeleteOpen.value = true;
}

async function onDelete() {
  if (!deletingPainting.value) {
    return;
  }

  try {
    paintings.value = await $api<Painting[]>(
      `/admin/painting/${categoryId}/${deletingPainting.value.id}`,
      {
        method: "DELETE",
      },
    );
  } catch (error) {
    toast.add({
      title: "Could not delete painting",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Painting deleted", color: "success" });
  isDeleteOpen.value = false;
}

useSortable(".paintings-tbody", paintings, {
  animation: 150,
  handle: ".drag-handle",
  ghostClass: "opacity-50",
  setData: (dataTransfer, dragEl) => {
    dataTransfer.setDragImage(dragEl.querySelector("img")!.parentElement!, 24, 24);
  },
  onUpdate: async (event) => {
    const previous = [...paintings.value];
    moveArrayElement(paintings, event.oldIndex!, event.newIndex!, event);
    await nextTick();

    try {
      paintings.value = await $api<Painting[]>(
        `/admin/paintings-sort/${categoryId}`,
        {
          method: "PATCH",
          body: paintings.value.map((painting) => painting.id),
        },
      );
    } catch (error) {
      paintings.value = previous;
      toast.add({
        title: "Could not reorder paintings",
        description: getErrorMessage(error),
        color: "error",
      });
    }
  },
});
</script>

<template>
  <UDashboardPanel id="admin-paintings">
    <template #header>
      <UDashboardNavbar :title="category.name">
        <template #leading>
          <UButton
            icon="i-lucide-arrow-left"
            color="neutral"
            variant="ghost"
            to="/admin/categories"
            aria-label="Back to categories"
          />
        </template>

        <template #right>
          <USlideover v-model:open="isCreateOpen" title="New painting">
            <UButton label="New painting" icon="i-lucide-plus" />

            <template #body>
              <UForm
                :schema="createSchema"
                :state="createState"
                class="space-y-4"
                @submit="onCreate"
              >
                <UFormField label="Name" name="name">
                  <UInput v-model="createState.name" class="w-full" />
                </UFormField>

                <UFormField label="Medium" name="medium">
                  <UInput
                    v-model="createState.medium"
                    placeholder="Oil on canvas"
                    class="w-full"
                  />
                </UFormField>

                <UFormField label="Dimensions" name="dimensions">
                  <UInput
                    v-model="createState.dimensions"
                    placeholder="24 × 36 in"
                    class="w-full"
                  />
                </UFormField>

                <UFormField label="Image" name="img">
                  <UFileUpload
                    v-model="createState.img"
                    accept="image/*"
                    class="min-h-48 w-full"
                  />
                </UFormField>

                <UButton type="submit" label="Create painting" block />
              </UForm>
            </template>
          </USlideover>
        </template>
      </UDashboardNavbar>
    </template>

    <template #body>
      <UTable
        :data="paintings"
        :columns="columns"
        :ui="{ tbody: 'paintings-tbody' }"
      >
        <template #order-cell>
          <UButton
            icon="i-solar-move-vertical-broken"
            color="neutral"
            variant="ghost"
            aria-label="Drag to reorder"
            class="drag-handle cursor-grab active:cursor-grabbing"
          />
        </template>

        <template #img_md-cell="{ row }">
          <div>
            <img
              :src="row.original.img_md"
              :alt="row.original.name"
              class="size-12 max-w-none rounded object-cover"
            />
          </div>
        </template>

        <template #actions-cell="{ row }">
          <div class="flex justify-end gap-2">
            <UButton
              label="Edit"
              icon="i-lucide-pencil"
              color="neutral"
              variant="subtle"
              :aria-label="`Edit ${row.original.name}`"
              @click="openEdit(row.original)"
            />
            <UButton
              label="Delete"
              icon="i-lucide-trash-2"
              color="error"
              variant="subtle"
              :aria-label="`Delete ${row.original.name}`"
              @click="openDelete(row.original)"
            />
          </div>
        </template>
      </UTable>

      <USlideover v-model:open="isEditOpen" title="Edit painting">
        <template #body>
          <UForm
            :schema="editSchema"
            :state="editState"
            class="space-y-4"
            @submit="onEdit"
          >
            <UFormField label="Name" name="name">
              <UInput v-model="editState.name" class="w-full" />
            </UFormField>

            <UFormField label="Medium" name="medium">
              <UInput
                v-model="editState.medium"
                placeholder="Oil on canvas"
                class="w-full"
              />
            </UFormField>

            <UFormField label="Dimensions" name="dimensions">
              <UInput
                v-model="editState.dimensions"
                placeholder="24 × 36 in"
                class="w-full"
              />
            </UFormField>

            <UFormField
              label="Image"
              name="img"
              description="Leave empty to keep the current image."
            >
              <img
                v-if="editingPainting"
                :src="editingPainting.img_md"
                :alt="editingPainting.name"
                class="mb-2 h-32 rounded object-cover"
              />
              <UFileUpload
                v-model="editState.img"
                accept="image/*"
                class="min-h-48 w-full"
              />
            </UFormField>

            <UButton type="submit" label="Save changes" block />
          </UForm>
        </template>
      </USlideover>

      <UModal
        v-model:open="isDeleteOpen"
        title="Delete painting?"
        :ui="{ footer: 'justify-end' }"
      >
        <template #body>
          <p>
            This will permanently delete
            <strong>{{ deletingPainting?.name }}</strong
            >. This can't be undone.
          </p>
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
