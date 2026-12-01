<script setup lang="ts">
import * as z from "zod";
import type { FormSubmitEvent } from "@nuxt/ui";

useSeoMeta({
  title: "Admin | Dan San Souci",
  robots: "noindex, nofollow",
});

const schema = z.object({
  email: z.email("Please enter a valid email address."),
  password: z.string("Please enter your password.").min(1, "Please enter your password."),
});

type Schema = z.output<typeof schema>;

const state = reactive<Partial<Schema>>({
  email: undefined,
  password: undefined,
});

async function onSubmit(_event: FormSubmitEvent<Schema>) {
  await navigateTo("/admin/categories");
}
</script>

<template>
  <UContainer class="flex min-h-[calc(100dvh-60px)] items-center justify-center py-12">
    <UCard class="w-full max-w-sm">
      <template #header>
        <h1 class="text-lg font-semibold">
          Admin Sign In
        </h1>
      </template>

      <UForm
        :schema="schema"
        :state="state"
        class="space-y-4"
        @submit="onSubmit"
      >
        <UFormField label="Email" name="email">
          <UInput
            v-model="state.email"
            type="email"
            autocomplete="email"
            class="w-full"
          />
        </UFormField>

        <UFormField label="Password" name="password">
          <UInput
            v-model="state.password"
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
