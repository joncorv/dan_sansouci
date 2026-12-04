<script setup lang="ts">
import * as z from "zod";
import type { FormSubmitEvent, TableColumn } from "@nuxt/ui";

definePageMeta({
  layout: "admin",
  pageTransition: false,
});

useSeoMeta({
  title: "Categories | Admin",
  robots: "noindex, nofollow",
});

const { $api } = useNuxtApp();
const toast = useToast();

const { data: categories } = await useFetch<Category[]>("/admin/category", {
  $fetch: $api,
  default: () => [],
});

const columns: TableColumn<Category>[] = [
  { id: "order", header: "Order" },
  { accessorKey: "img_md", header: "Image" },
  { accessorKey: "name", header: "Name" },
  { id: "actions", header: "Actions", meta: { class: { th: "text-right" } } },
];

const isCreateOpen = ref(false);

const createSchema = z.object({
  name: z.string("Please enter a name.").trim().min(1, "Please enter a name."),
  description: z.string().trim().optional(),
  img: z.instanceof(File, { message: "Please choose an image." }),
});

type CreateSchema = z.output<typeof createSchema>;

const createState = reactive<Partial<CreateSchema>>({
  name: undefined,
  description: undefined,
  img: undefined,
});

async function onCreate(event: FormSubmitEvent<CreateSchema>) {
  const body = new FormData();
  body.append("name", event.data.name);
  if (event.data.description) {
    body.append("description", event.data.description);
  }
  body.append("idx", String(categories.value.length));
  body.append("img", event.data.img);

  try {
    categories.value = await $api<Category[]>("/admin/category", {
      method: "POST",
      body,
    });
  } catch (error) {
    toast.add({
      title: "Could not create category",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Category created", color: "success" });
  createState.name = undefined;
  createState.description = undefined;
  createState.img = undefined;
  isCreateOpen.value = false;
}

const isEditOpen = ref(false);
const editingCategory = ref<Category>();

const editSchema = z.object({
  name: z.string("Please enter a name.").trim().min(1, "Please enter a name."),
  description: z.string().trim().optional(),
  img: z.instanceof(File, { message: "Please choose an image." }).optional(),
});

type EditSchema = z.output<typeof editSchema>;

const editState = reactive<Partial<EditSchema>>({
  name: undefined,
  description: undefined,
  img: undefined,
});

function openEdit(category: Category) {
  editingCategory.value = category;
  editState.name = category.name;
  editState.description = category.description ?? undefined;
  editState.img = undefined;
  isEditOpen.value = true;
}

async function onEdit(event: FormSubmitEvent<EditSchema>) {
  if (!editingCategory.value) {
    return;
  }

  const body = new FormData();
  body.append("name", event.data.name);
  body.append("description", event.data.description ?? "");
  if (event.data.img) {
    body.append("img", event.data.img);
  }

  try {
    categories.value = await $api<Category[]>(
      `/admin/category/${editingCategory.value.category_id}`,
      {
        method: "PATCH",
        body,
      },
    );
  } catch (error) {
    toast.add({
      title: "Could not update category",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Category updated", color: "success" });
  isEditOpen.value = false;
}

const isDeleteOpen = ref(false);
const deletingCategory = ref<Category>();

function openDelete(category: Category) {
  deletingCategory.value = category;
  isDeleteOpen.value = true;
}

async function onDelete() {
  if (!deletingCategory.value) {
    return;
  }

  try {
    categories.value = await $api<Category[]>(
      `/admin/category/${deletingCategory.value.category_id}`,
      {
        method: "DELETE",
      },
    );
  } catch (error) {
    toast.add({
      title: "Could not delete category",
      description: getErrorMessage(error),
      color: "error",
    });
    return;
  }

  toast.add({ title: "Category deleted", color: "success" });
  isDeleteOpen.value = false;
}

async function moveCategory(index: number, offset: -1 | 1) {
  const current = categories.value[index];
  const neighbour = categories.value[index + offset];
  if (!current || !neighbour) {
    return;
  }

  const reordered = categories.value
    .with(index, neighbour)
    .with(index + offset, current);

  try {
    categories.value = await $api<Category[]>("/admin/categories-sort", {
      method: "PATCH",
      body: reordered.map((category) => category.category_id),
    });
  } catch (error) {
    toast.add({
      title: "Could not reorder categories",
      description: getErrorMessage(error),
      color: "error",
    });
  }
}
</script>

<template>
  <UDashboardPanel id="admin-categories">
    <template #header>
      <UDashboardNavbar title="Categories">
        <template #right>
          <USlideover v-model:open="isCreateOpen" title="New category">
            <UButton label="New category" icon="i-lucide-plus" />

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

                <UFormField label="Description" name="description">
                  <UTextarea
                    v-model="createState.description"
                    :rows="4"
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

                <UButton type="submit" label="Create category" block />
              </UForm>
            </template>
          </USlideover>
        </template>
      </UDashboardNavbar>
    </template>

    <template #body>
      <UTable :data="categories" :columns="columns">
        <template #order-cell="{ row }">
          <div class="flex gap-1">
            <UButton
              icon="i-lucide-arrow-up"
              color="neutral"
              variant="subtle"
              :disabled="row.index === 0"
              :aria-label="`Move ${row.original.name} up`"
              loading-auto
              @click="moveCategory(row.index, -1)"
            />
            <UButton
              icon="i-lucide-arrow-down"
              color="neutral"
              variant="subtle"
              :disabled="row.index === categories.length - 1"
              :aria-label="`Move ${row.original.name} down`"
              loading-auto
              @click="moveCategory(row.index, 1)"
            />
          </div>
        </template>

        <template #img_md-cell="{ row }">
          <img
            :src="row.original.img_md"
            :alt="row.original.name"
            class="size-12 rounded object-cover"
          />
        </template>

        <template #actions-cell="{ row }">
          <div class="flex justify-end gap-2">
            <UButton
              label="Paintings"
              icon="i-lucide-images"
              color="neutral"
              variant="subtle"
              :to="`/admin/paintings/${row.original.category_id}`"
              :aria-label="`Manage paintings in ${row.original.name}`"
            />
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

      <USlideover v-model:open="isEditOpen" title="Edit category">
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

            <UFormField label="Description" name="description">
              <UTextarea
                v-model="editState.description"
                :rows="4"
                class="w-full"
              />
            </UFormField>

            <UFormField
              label="Image"
              name="img"
              description="Leave empty to keep the current image."
            >
              <img
                v-if="editingCategory"
                :src="editingCategory.img_md"
                :alt="editingCategory.name"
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
        title="Delete category?"
        :ui="{ footer: 'justify-end' }"
      >
        <template #body>
          <p>
            This will permanently delete
            <strong>{{ deletingCategory?.name }}</strong>
            and all of its paintings. This can't be undone.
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
