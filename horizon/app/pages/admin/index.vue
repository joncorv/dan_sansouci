<script setup lang="ts">
import * as z from "zod";
import type { FormSubmitEvent } from "@nuxt/ui";

const { $api } = useNuxtApp();

// const { data: slides } = await useFetch<Slideshow[]>("/slideshow", {
//   baseURL: apiBase,
//   default: () => [],
// });

useSeoMeta({
  title: "Admin | Dan San Souci",
  robots: "noindex, nofollow",
});

const schema = z.object({
  username: z
    .string("Please enter your username")
    .min(1, "Please enter your username")
    .max(64, "That username is too long"),
  password: z
    .string("Please enter your password.")
    .min(1, "Please enter your password.")
    .max(64, "That password is too long"),
});

type Schema = z.output<typeof schema>;

const loginState = reactive<Partial<Schema>>({
  username: undefined,
  password: undefined,
});

async function onSubmit(_event: FormSubmitEvent<Schema>) {
  const response = await $api("/login", {
    method: "POST",
    body: {
      username: loginState.username,
      password: loginState.password,
    },
  });

  console.log(response);

  await navigateTo("/admin/categories");
}
</script>

<template>
  <UContainer
    class="flex min-h-[calc(100dvh-60px)] items-center justify-center py-12"
  >
    <UCard class="w-full max-w-sm">
      <template #header>
        <h1 class="text-lg font-semibold">Admin Sign In</h1>
      </template>

      <UForm
        :schema="schema"
        :state="loginState"
        class="space-y-4"
        @submit="onSubmit"
      >
        <UFormField label="Username" name="username">
          <UInput
            v-model="loginState.username"
            type="text"
            autocomplete="on"
            class="w-full"
          />
        </UFormField>

        <UFormField label="Password" name="password">
          <UInput
            v-model="loginState.password"
            type="password"
            autocomplete="current-password"
            class="w-full"
          />
        </UFormField>

        <UButton type="submit" label="Sign In" block />
      </UForm>
    </UCard>
  </UContainer>
</template>
