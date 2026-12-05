<script setup lang="ts">
import * as z from "zod";
import type { AuthFormField, FormSubmitEvent } from "@nuxt/ui";

const { $api } = useNuxtApp();

useSeoMeta({
  title: "Admin | Dan San Souci",
  robots: "noindex, nofollow",
});

const fields: AuthFormField[] = [
  {
    name: "username",
    type: "text",
    label: "Username",
    autocomplete: "username",
  },
  {
    name: "password",
    type: "password",
    label: "Password",
    autocomplete: "current-password",
  },
];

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

const loginError = ref<string>();

async function onSubmit(event: FormSubmitEvent<Schema>) {
  loginError.value = undefined;

  try {
    await $api("/login", {
      method: "POST",
      body: event.data,
    });
  } catch (error) {
    loginError.value = getErrorMessage(error);
    return;
  }

  await navigateTo("/admin/categories");
}
</script>

<template>
  <UContainer
    class="flex min-h-[calc(100dvh-60px)] items-center justify-center py-12"
  >
    <UPageCard class="w-full max-w-sm">
      <UAuthForm
        :schema="schema"
        :fields="fields"
        title="Admin Sign In"
        icon="i-lucide-lock"
        :submit="{ label: 'Sign In' }"
        loading-auto
        @submit="onSubmit"
      >
        <template #validation>
          <UAlert
            v-if="loginError"
            color="error"
            icon="i-lucide-info"
            title="Error signing in"
            :description="loginError"
          />
        </template>
      </UAuthForm>
    </UPageCard>
  </UContainer>
</template>
