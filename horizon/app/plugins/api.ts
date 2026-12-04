export default defineNuxtPlugin((nuxtApp) => {
  const { apiBase } = useRuntimeConfig().public;

  const api = $fetch.create({
    baseURL: apiBase,
    credentials: "include",
    async onResponseError({ request, response }) {
      if (response.status === 401 && request !== "/login") {
        await nuxtApp.runWithContext(() => navigateTo("/admin"));
      }
    },
  });

  return { provide: { api } };
});
