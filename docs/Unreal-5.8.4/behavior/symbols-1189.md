# Записи 1188001–1189000

[По модулям](README.md) · [Предыдущий том](symbols-1188.md) · [Следующий том](symbols-1190.md)

<a id="sym-1188001"></a>

## SwappyVk_setQueueFamilyIndex

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 144 · function

```
void SwappyVk_setQueueFamilyIndex(VkDevice device,VkQueue queue,uint32_t queueFamilyIndex)
```

Передаёт управление fpSwappyVk_setQueueFamilyIndex с аргументами device, queue, queueFamilyIndex. Сам вызов записан как отдельная инструкция.

AST · строки 144–148

```
147 Вызывает fpSwappyVk_setQueueFamilyIndex(device, queue, queueFamilyIndex)
```

<a id="sym-1188002"></a>

## SwappyVk_initAndGetRefreshCycleDuration

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 150 · function

```
bool SwappyVk_initAndGetRefreshCycleDuration(JNIEnv * env,jobject jactivity,VkPhysicalDevice physicalDevice,VkDevice device,VkSwapchainKHR swapchain,uint64_t * pRefreshDuration)
```

Возвращает результат fpSwappyVk_initAndGetRefreshCycleDuration с аргументами env, jactivity, physicalDevice, device, swapchain, pRefreshDuration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–157

```
156 Возвращает fpSwappyVk_initAndGetRefreshCycleDuration(env, jactivity, physicalDevice, device, swapchain, pRefreshDuration)
```

<a id="sym-1188003"></a>

## SwappyVk_setWindow

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 159 · function

```
void SwappyVk_setWindow(VkDevice device,VkSwapchainKHR swapchain,ANativeWindow * window)
```

Передаёт управление fpSwappyVk_setWindow с аргументами device, swapchain, window. Сам вызов записан как отдельная инструкция.

AST · строки 159–163

```
162 Вызывает fpSwappyVk_setWindow(device, swapchain, window)
```

<a id="sym-1188004"></a>

## SwappyVk_setSwapIntervalNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 165 · function

```
void SwappyVk_setSwapIntervalNS(VkDevice device,VkSwapchainKHR swapchain,uint64_t swap_ns)
```

Передаёт управление fpSwappyVk_setSwapIntervalNS с аргументами device, swapchain, swap_ns. Сам вызов записан как отдельная инструкция.

AST · строки 165–169

```
168 Вызывает fpSwappyVk_setSwapIntervalNS(device, swapchain, swap_ns)
```

<a id="sym-1188005"></a>

## SwappyVk_queuePresent

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 171 · function

```
VkResult SwappyVk_queuePresent(VkQueue queue,const VkPresentInfoKHR * pPresentInfo)
```

Возвращает результат fpSwappyVk_queuePresent с аргументами queue, pPresentInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает fpSwappyVk_queuePresent(queue, pPresentInfo)
```

<a id="sym-1188006"></a>

## SwappyVk_destroySwapchain

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 177 · function

```
void SwappyVk_destroySwapchain(VkDevice device,VkSwapchainKHR swapchain)
```

Передаёт управление fpSwappyVk_destroySwapchain с аргументами device, swapchain. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает fpSwappyVk_destroySwapchain(device, swapchain)
```

<a id="sym-1188007"></a>

## SwappyVk_destroyDevice

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 182 · function

```
void SwappyVk_destroyDevice(VkDevice device)
```

Передаёт управление fpSwappyVk_destroyDevice с аргументами device. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает fpSwappyVk_destroyDevice(device)
```

<a id="sym-1188008"></a>

## SwappyVk_setAutoSwapInterval

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 187 · function

```
void SwappyVk_setAutoSwapInterval(bool enabled)
```

Передаёт управление fpSwappyVk_setAutoSwapInterval с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает fpSwappyVk_setAutoSwapInterval(enabled)
```

<a id="sym-1188009"></a>

## SwappyVk_setAutoPipelineMode

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 192 · function

```
void SwappyVk_setAutoPipelineMode(bool enabled)
```

Передаёт управление fpSwappyVk_setAutoPipelineMode с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает fpSwappyVk_setAutoPipelineMode(enabled)
```

<a id="sym-1188010"></a>

## SwappyVk_setMaxAutoSwapIntervalNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 197 · function

```
void SwappyVk_setMaxAutoSwapIntervalNS(uint64_t max_swap_ns)
```

Передаёт управление fpSwappyVk_setMaxAutoSwapIntervalNS с аргументами max_swap_ns. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает fpSwappyVk_setMaxAutoSwapIntervalNS(max_swap_ns)
```

<a id="sym-1188011"></a>

## SwappyVk_setFenceTimeoutNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 202 · function

```
void SwappyVk_setFenceTimeoutNS(uint64_t fence_timeout_ns)
```

Передаёт управление fpSwappyVk_setFenceTimeoutNS с аргументами fence_timeout_ns. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает fpSwappyVk_setFenceTimeoutNS(fence_timeout_ns)
```

<a id="sym-1188012"></a>

## SwappyVk_getFenceTimeoutNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 207 · function

```
uint64_t SwappyVk_getFenceTimeoutNS()
```

Возвращает результат fpSwappyVk_getFenceTimeoutNS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает fpSwappyVk_getFenceTimeoutNS()
```

<a id="sym-1188013"></a>

## SwappyVk_injectTracer

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 212 · function

```
void SwappyVk_injectTracer(const SwappyTracer * tracer)
```

Передаёт управление fpSwappyVk_injectTracer с аргументами tracer. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает fpSwappyVk_injectTracer(tracer)
```

<a id="sym-1188014"></a>

## SwappyVk_uninjectTracer

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 217 · function

```
void SwappyVk_uninjectTracer(const SwappyTracer * tracer)
```

Передаёт управление fpSwappyVk_uninjectTracer с аргументами tracer. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает fpSwappyVk_uninjectTracer(tracer)
```

<a id="sym-1188015"></a>

## SwappyVk_setFunctionProvider

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 222 · function

```
void SwappyVk_setFunctionProvider(const SwappyVkFunctionProvider * pSwappyVkFunctionProvider)
```

Передаёт управление fpSwappyVk_setFunctionProvider с аргументами pSwappyVkFunctionProvider. Сам вызов записан как отдельная инструкция.

AST · строки 222–226

```
225 Вызывает fpSwappyVk_setFunctionProvider(pSwappyVkFunctionProvider)
```

<a id="sym-1188016"></a>

## SwappyVk_getSwapIntervalNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 228 · function

```
uint64_t SwappyVk_getSwapIntervalNS(VkSwapchainKHR swapchain)
```

Возвращает результат fpSwappyVk_getSwapIntervalNS с аргументами swapchain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает fpSwappyVk_getSwapIntervalNS(swapchain)
```

<a id="sym-1188017"></a>

## SwappyVk_getSupportedRefreshPeriodsNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 233 · function

```
int SwappyVk_getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries,VkSwapchainKHR swapchain)
```

Возвращает результат fpSwappyVk_getSupportedRefreshPeriodsNS с аргументами out_refreshrates, allocated_entries, swapchain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–238

```
237 Возвращает fpSwappyVk_getSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries, swapchain)
```

<a id="sym-1188018"></a>

## SwappyVk_isEnabled

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 240 · function

```
bool SwappyVk_isEnabled(VkSwapchainKHR swapchain,bool * isEnabled)
```

Возвращает результат fpSwappyVk_isEnabled с аргументами swapchain, isEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает fpSwappyVk_isEnabled(swapchain, isEnabled)
```

<a id="sym-1188019"></a>

## SwappyVk_enableStats

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 245 · function

```
void SwappyVk_enableStats(VkSwapchainKHR swapchain,bool enabled)
```

Передаёт управление fpSwappyVk_enableStats с аргументами swapchain, enabled. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает fpSwappyVk_enableStats(swapchain, enabled)
```

<a id="sym-1188020"></a>

## SwappyVk_recordFrameStart

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 250 · function

```
void SwappyVk_recordFrameStart(VkQueue queue,VkSwapchainKHR swapchain,uint32_t image)
```

Передаёт управление fpSwappyVk_recordFrameStart с аргументами queue, swapchain, image. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает fpSwappyVk_recordFrameStart(queue, swapchain, image)
```

<a id="sym-1188021"></a>

## SwappyVk_getStats

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 255 · function

```
void SwappyVk_getStats(VkSwapchainKHR swapchain,SwappyStats * swappyStats)
```

Передаёт управление fpSwappyVk_getStats с аргументами swapchain, swappyStats. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает fpSwappyVk_getStats(swapchain, swappyStats)
```

<a id="sym-1188022"></a>

## SwappyVk_clearStats

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 260 · function

```
void SwappyVk_clearStats(VkSwapchainKHR swapchain)
```

Передаёт управление fpSwappyVk_clearStats с аргументами swapchain. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает fpSwappyVk_clearStats(swapchain)
```

<a id="sym-1188023"></a>

## SwappyVk_resetFramePacing

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 265 · function

```
void SwappyVk_resetFramePacing(VkSwapchainKHR swapchain)
```

Передаёт управление fpSwappyVk_resetFramePacing с аргументами swapchain. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает fpSwappyVk_resetFramePacing(swapchain)
```

<a id="sym-1188024"></a>

## SwappyVk_enableFramePacing

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 270 · function

```
void SwappyVk_enableFramePacing(VkSwapchainKHR swapchain,bool enable)
```

Передаёт управление fpSwappyVk_enableFramePacing с аргументами swapchain, enable. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает fpSwappyVk_enableFramePacing(swapchain, enable)
```

<a id="sym-1188025"></a>

## SwappyVk_enableBlockingWait

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 275 · function

```
void SwappyVk_enableBlockingWait(VkSwapchainKHR swapchain,bool enable)
```

Передаёт управление fpSwappyVk_enableBlockingWait с аргументами swapchain, enable. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает fpSwappyVk_enableBlockingWait(swapchain, enable)
```

<a id="sym-1188026"></a>

## SwappyGL_init

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 280 · function

```
bool SwappyGL_init(JNIEnv * env,jobject jactivity)
```

Возвращает результат fpSwappyGL_init с аргументами env, jactivity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает fpSwappyGL_init(env, jactivity)
```

<a id="sym-1188027"></a>

## SwappyGL_isEnabled

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 285 · function

```
bool SwappyGL_isEnabled()
```

Возвращает результат fpSwappyGL_isEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает fpSwappyGL_isEnabled()
```

<a id="sym-1188028"></a>

## SwappyGL_destroy

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 290 · function

```
void SwappyGL_destroy()
```

Передаёт управление fpSwappyGL_destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает fpSwappyGL_destroy()
```

<a id="sym-1188029"></a>

## SwappyGL_setWindow

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 295 · function

```
bool SwappyGL_setWindow(ANativeWindow * window)
```

Возвращает результат fpSwappyGL_setWindow с аргументами window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает fpSwappyGL_setWindow(window)
```

<a id="sym-1188030"></a>

## SwappyGL_swap

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 300 · function

```
bool SwappyGL_swap(EGLDisplay display,EGLSurface surface)
```

Возвращает результат fpSwappyGL_swap с аргументами display, surface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает fpSwappyGL_swap(display, surface)
```

<a id="sym-1188031"></a>

## SwappyGL_setUseAffinity

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 305 · function

```
void SwappyGL_setUseAffinity(bool tf)
```

Передаёт управление fpSwappyGL_setUseAffinity с аргументами tf. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает fpSwappyGL_setUseAffinity(tf)
```

<a id="sym-1188032"></a>

## SwappyGL_setSwapIntervalNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 310 · function

```
void SwappyGL_setSwapIntervalNS(uint64_t swap_ns)
```

Передаёт управление fpSwappyGL_setSwapIntervalNS с аргументами swap_ns. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает fpSwappyGL_setSwapIntervalNS(swap_ns)
```

<a id="sym-1188033"></a>

## SwappyGL_setFenceTimeoutNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 315 · function

```
void SwappyGL_setFenceTimeoutNS(uint64_t fence_timeout_ns)
```

Передаёт управление fpSwappyGL_setFenceTimeoutNS с аргументами fence_timeout_ns. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает fpSwappyGL_setFenceTimeoutNS(fence_timeout_ns)
```

<a id="sym-1188034"></a>

## SwappyGL_getRefreshPeriodNanos

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 320 · function

```
uint64_t SwappyGL_getRefreshPeriodNanos()
```

Возвращает результат fpSwappyGL_getRefreshPeriodNanos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает fpSwappyGL_getRefreshPeriodNanos()
```

<a id="sym-1188035"></a>

## SwappyGL_getSwapIntervalNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 325 · function

```
uint64_t SwappyGL_getSwapIntervalNS()
```

Возвращает результат fpSwappyGL_getSwapIntervalNS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает fpSwappyGL_getSwapIntervalNS()
```

<a id="sym-1188036"></a>

## SwappyGL_getUseAffinity

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 330 · function

```
bool SwappyGL_getUseAffinity()
```

Возвращает результат fpSwappyGL_getUseAffinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает fpSwappyGL_getUseAffinity()
```

<a id="sym-1188037"></a>

## SwappyGL_getFenceTimeoutNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 335 · function

```
uint64_t SwappyGL_getFenceTimeoutNS()
```

Возвращает результат fpSwappyGL_getFenceTimeoutNS без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает fpSwappyGL_getFenceTimeoutNS()
```

<a id="sym-1188038"></a>

## SwappyGL_setBufferStuffingFixWait

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 340 · function

```
void SwappyGL_setBufferStuffingFixWait(int32_t n_frames)
```

Передаёт управление fpSwappyGL_setBufferStuffingFixWait с аргументами n_frames. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает fpSwappyGL_setBufferStuffingFixWait(n_frames)
```

<a id="sym-1188039"></a>

## SwappyGL_getSupportedRefreshPeriodsNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 345 · function

```
int SwappyGL_getSupportedRefreshPeriodsNS(uint64_t * out_refreshrates,int allocated_entries)
```

Возвращает результат fpSwappyGL_getSupportedRefreshPeriodsNS с аргументами out_refreshrates, allocated_entries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает fpSwappyGL_getSupportedRefreshPeriodsNS(out_refreshrates, allocated_entries)
```

<a id="sym-1188040"></a>

## SwappyGL_onChoreographer

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 350 · function

```
void SwappyGL_onChoreographer(int64_t frameTimeNanos)
```

Передаёт управление fpSwappyGL_onChoreographer с аргументами frameTimeNanos. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает fpSwappyGL_onChoreographer(frameTimeNanos)
```

<a id="sym-1188041"></a>

## SwappyGL_injectTracer

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 355 · function

```
void SwappyGL_injectTracer(const SwappyTracer * t)
```

Передаёт управление fpSwappyGL_injectTracer с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает fpSwappyGL_injectTracer(t)
```

<a id="sym-1188042"></a>

## SwappyGL_setAutoSwapInterval

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 360 · function

```
void SwappyGL_setAutoSwapInterval(bool enabled)
```

Передаёт управление fpSwappyGL_setAutoSwapInterval с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает fpSwappyGL_setAutoSwapInterval(enabled)
```

<a id="sym-1188043"></a>

## SwappyGL_setMaxAutoSwapIntervalNS

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 365 · function

```
void SwappyGL_setMaxAutoSwapIntervalNS(uint64_t max_swap_ns)
```

Передаёт управление fpSwappyGL_setMaxAutoSwapIntervalNS с аргументами max_swap_ns. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает fpSwappyGL_setMaxAutoSwapIntervalNS(max_swap_ns)
```

<a id="sym-1188044"></a>

## SwappyGL_setAutoPipelineMode

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 370 · function

```
void SwappyGL_setAutoPipelineMode(bool enabled)
```

Передаёт управление fpSwappyGL_setAutoPipelineMode с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает fpSwappyGL_setAutoPipelineMode(enabled)
```

<a id="sym-1188045"></a>

## SwappyGL_enableStats

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 375 · function

```
void SwappyGL_enableStats(bool enabled)
```

Передаёт управление fpSwappyGL_enableStats с аргументами enabled. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает fpSwappyGL_enableStats(enabled)
```

<a id="sym-1188046"></a>

## SwappyGL_recordFrameStart

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 380 · function

```
void SwappyGL_recordFrameStart(EGLDisplay display,EGLSurface surface)
```

Передаёт управление fpSwappyGL_recordFrameStart с аргументами display, surface. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает fpSwappyGL_recordFrameStart(display, surface)
```

<a id="sym-1188047"></a>

## SwappyGL_getStats

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 385 · function

```
void SwappyGL_getStats(SwappyStats * swappyStats)
```

Передаёт управление fpSwappyGL_getStats с аргументами swappyStats. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает fpSwappyGL_getStats(swappyStats)
```

<a id="sym-1188048"></a>

## SwappyGL_uninjectTracer

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 390 · function

```
void SwappyGL_uninjectTracer(const SwappyTracer * t)
```

Передаёт управление fpSwappyGL_uninjectTracer с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает fpSwappyGL_uninjectTracer(t)
```

<a id="sym-1188049"></a>

## SwappyGL_clearStats

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 395 · function

```
void SwappyGL_clearStats()
```

Передаёт управление fpSwappyGL_clearStats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает fpSwappyGL_clearStats()
```

<a id="sym-1188050"></a>

## SwappyGL_resetFramePacing

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 400 · function

```
void SwappyGL_resetFramePacing()
```

Передаёт управление fpSwappyGL_resetFramePacing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 400–403

```
402 Вызывает fpSwappyGL_resetFramePacing()
```

<a id="sym-1188051"></a>

## SwappyGL_enableFramePacing

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 405 · function

```
void SwappyGL_enableFramePacing(bool enable)
```

Передаёт управление fpSwappyGL_enableFramePacing с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает fpSwappyGL_enableFramePacing(enable)
```

<a id="sym-1188052"></a>

## SwappyGL_enableBlockingWait

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.cpp, строка 410 · function

```
void SwappyGL_enableBlockingWait(bool enable)
```

Передаёт управление fpSwappyGL_enableBlockingWait с аргументами enable. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает fpSwappyGL_enableBlockingWait(enable)
```

<a id="sym-1188053"></a>

## LoadSwappy

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.h, строка 7 · prototype

```
void LoadSwappy()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187995)

<a id="sym-1188054"></a>

## UnloadSwappy

Source/Runtime/Core/Private/Android/AndroidSwappyLoader.h, строка 8 · prototype

```
void UnloadSwappy()
```

[Разбор связанной реализации](symbols-1188.md#sym-1187996)

<a id="sym-1188055"></a>

## ENUM_VKQUALITY_ENTRYPOINTS

Source/Runtime/Core/Private/Android/AndroidVKQuality.cpp, строка 31 · prototype

```
ENUM_VKQUALITY_ENTRYPOINTS(ENUM_VKQUALITY_TYPE)
```

[Одноимённые определения макроса](macros.md#macro-515)

<a id="sym-1188056"></a>

## AndroidThunkCpp_GetAssetManager

Source/Runtime/Core/Private/Android/AndroidVKQuality.cpp, строка 33 · prototype

```
AAssetManager * AndroidThunkCpp_GetAssetManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1188057"></a>

## AndroidVKQuality::ENUM_VKQUALITY_ENTRYPOINTS

Source/Runtime/Core/Private/Android/AndroidVKQuality.cpp, строка 42 · prototype

```
AndroidVKQuality::ENUM_VKQUALITY_ENTRYPOINTS(ENUM_VKQUALITY_FPTRS)
```

[Одноимённые определения макроса](macros.md#macro-515)

Употребления имени в той же области · [строка 58](symbols-1189.md#sym-1188058) · [строка 98](symbols-1189.md#sym-1188059)

<a id="sym-1188058"></a>

## AndroidVKQuality::LoadVkQuality

Source/Runtime/Core/Private/Android/AndroidVKQuality.cpp, строка 44 · function

```
bool AndroidVKQuality::LoadVkQuality(const char * GLESVersionString,void * VulkanPhysicalDeviceProperties)
```

AST · строки 44–89

```
47 Записывает в VKQualityLib значение dlopen("libvkquality.so", RTLD_NOW | RTLD_LOCAL)
49 Если (!VKQualityLib)
51   Вызывает UE_LOGF(LogAndroid, Warning, "VKQuality: libvkquality.so could not be loaded")
52   Возвращает false
56 Объявляет — bool bLoadedAllEntryPoints = true;
57 Операция — #define ENUM_VKQUALITY_LOAD(f) f = (f##_t)dlsym(VKQualityLib, #f); bLoadedAllEntryPoints = bLoadedAllEntryPoints && (f != nullptr);
58 Вызывает ENUM_VKQUALITY_ENTRYPOINTS(ENUM_VKQUALITY_LOAD)
60 Если (!bLoadedAllEntryPoints)
62   Вызывает UE_LOGF(LogAndroid, Warning, "VKQuality: not all entrypoints were loaded correctly")
64   Вызывает UnloadVkQuality()
65   Возвращает false
68 Объявляет — vkqGraphicsAPIInfo APIInfo = { GLESVersionString, VulkanPhysicalDeviceProperties };
74 Объявляет — vkQualityInitResult Result = vkQuality_initializeFlagsInfo(AndroidJavaEnv::GetJavaEnv(), AndroidThunkCpp_GetAssetManager(), TCHAR_TO_UTF8(*GExternalFilePath), "vkqualitydata.vkq", &APIInfo, 0);
80 Если (Result != kSuccess)
82   Вызывает UE_LOGF(LogAndroid, Warning, "VKQuality: initialization failed with error %d", Result)
84   Вызывает UnloadVkQuality()
85   Возвращает false
88 Возвращает true
```

<a id="sym-1188059"></a>

## AndroidVKQuality::UnloadVkQuality

Source/Runtime/Core/Private/Android/AndroidVKQuality.cpp, строка 91 · function

```
void AndroidVKQuality::UnloadVkQuality()
```

AST · строки 91–101

```
93 Вызывает check(VKQualityLib)
95 Вызывает dlclose(VKQualityLib)
97 Операция — #define ENUM_VKQUALITY_NULLPTRS(f) f = nullptr;
98 Вызывает ENUM_VKQUALITY_ENTRYPOINTS(ENUM_VKQUALITY_NULLPTRS)
100 Записывает в VKQualityLib значение nullptr
```

<a id="sym-1188060"></a>

## AndroidVKQuality::GetVKQualityRecommendation

Source/Runtime/Core/Private/Android/AndroidVKQuality.cpp, строка 103 · function

```
FString AndroidVKQuality::GetVKQualityRecommendation()
```

AST · строки 103–120

```
105 Вызывает check(VKQualityLib)
107 Объявляет — vkQualityRecommendation Recommendation = vkQuality_getRecommendation();
109 Операция — #define ENUM_VKQUALITY_RECOMMENDATION_CASE(r) \ case kRecommendation##r: \ return TEXT(#r);
113 Выбор ветви — switch (Recommendation)
115   Вызывает ENUM_VKQUALITY_RECOMMENDATIONS(ENUM_VKQUALITY_RECOMMENDATION_CASE)
116   Ветка default
117     Вызывает UE_LOGF(LogAndroid, Warning, "VKQuality: unrecognized recommendation %d", Recommendation)
118     Возвращает TEXT("")
```

<a id="sym-1188061"></a>

## AndroidVKQuality::LoadVkQuality

Source/Runtime/Core/Private/Android/AndroidVKQuality.h, строка 11 · prototype

```
bool AndroidVKQuality::LoadVkQuality(const char * GLESVersionString,void * VulkanPhysicalDeviceProperties)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188058)

<a id="sym-1188062"></a>

## AndroidVKQuality::UnloadVkQuality

Source/Runtime/Core/Private/Android/AndroidVKQuality.h, строка 12 · prototype

```
void AndroidVKQuality::UnloadVkQuality()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188059)

<a id="sym-1188063"></a>

## AndroidVKQuality::GetVKQualityRecommendation

Source/Runtime/Core/Private/Android/AndroidVKQuality.h, строка 13 · prototype

```
FString AndroidVKQuality::GetVKQualityRecommendation()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188060)

<a id="sym-1188064"></a>

## synchronized

Source/Runtime/Core/Private/Apple/AppleAsyncTask.cpp, строка 31 · function

```
synchronized(RunningTasks)
```

AST с фрагментами · строки 31–34

```
33 Фрагмент с неоднозначным синтаксисом — [RunningTasks addObject:self]
33 Операция — ;
```

<a id="sym-1188065"></a>

## synchronized

Source/Runtime/Core/Private/Apple/AppleAsyncTask.cpp, строка 98 · function

```
synchronized(RunningTasks)
```

AST с фрагментами · строки 98–104

```
100 Если ([RunningTasks count] > 0)
102   Операция — CurrentTask
102   Фрагмент с неоднозначным синтаксисом — = [RunningTasks objectAtIndex:0]
```

<a id="sym-1188066"></a>

## synchronized

Source/Runtime/Core/Private/Apple/AppleAsyncTask.cpp, строка 119 · function

```
synchronized(RunningTasks)
```

AST с фрагментами · строки 119–122

```
121 Фрагмент с неоднозначным синтаксисом — [RunningTasks removeObjectAtIndex:0]
121 Операция — ;
```

<a id="sym-1188067"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Apple/AppleContactManager.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAppleContactManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1188068"></a>

## FAppleContactManager::FAppleContactManager

Source/Runtime/Core/Private/Apple/AppleContactManager.cpp, строка 9 · function

```
FAppleContactManager::FAppleContactManager()
```

AST с фрагментами · строки 9–12

```
11 Операция — ContactStore
11 Фрагмент с неоднозначным синтаксисом — = [[CNContactStore alloc] init]
```

<a id="sym-1188069"></a>

## FAppleContactManager::HaveContactAccessAuthorization

Source/Runtime/Core/Private/Apple/AppleContactManager.cpp, строка 14 · function

```
bool FAppleContactManager::HaveContactAccessAuthorization()
```

AST с фрагментами · строки 14–23

```
16 Объявляет — CNAuthorizationStatus AuthStatus = [CNContactStore authorizationStatusForEntityType: CNEntityTypeContacts];
18 Ветка препроцессора — #if PLATFORM_MAC
19   Возвращает AuthStatus == CNAuthorizationStatusAuthorized
20   Ветка препроцессора — #else
21     Возвращает AuthStatus == CNAuthorizationStatusLimited || AuthStatus == CNAuthorizationStatusAuthorized
```

<a id="sym-1188070"></a>

## FAppleContactManager::RequestContactAccess

Source/Runtime/Core/Private/Apple/AppleContactManager.cpp, строка 25 · function

```
void FAppleContactManager::RequestContactAccess()
```

AST с фрагментами · строки 25–38

```
27 Фрагмент с неоднозначным синтаксисом — [ContactStore requestAccessForEntityType:CNEntityTypeContacts completionHandler:^(BOOL Granted, NSError* _Nullable Error)
29 Если (!Granted)
31   Объявляет — const char* DomainCString = [Error.domain UTF8String]; UE_LOGF(LogAppleContactManager, Error, "Couldn't get access to contacts due to NSError %s:%lld", DomainCString, Error.code) } OnContactsPermissionChanged.Broadcast(static_cast<bool>(Granted));
37 Фрагмент с неоднозначным синтаксисом — ]
37 Операция — ;
```

<a id="sym-1188071"></a>

## FAppleContactManager::GetContactTypeForString

Source/Runtime/Core/Private/Apple/AppleContactManager.cpp, строка 40 · function

```
FAppleContactManager::ELabeledContactType FAppleContactManager::GetContactTypeForString(NSString * Label,bool bPhoneNumber)
```

AST с фрагментами · строки 40–58

```
42 Фрагмент с неоднозначным синтаксисом — if([Label isEqualToString: CNLabelHome]) { return ELabeledContactType::Home; } else if([Label isEqualToString: CNLabelWork]) { return ELabeledContactType::Work; } else if(bPhoneNumber && ([Label isEqualToString: CNLabelPhoneNumberMobile] || [Label isEqualToString: CNLabelPhoneNumberiPhone])) { return ELabeledContactType::Mobile; } else { return ELabeledContactType::Other; }
```

<a id="sym-1188072"></a>

## FAppleContactManager::GetAllContacts

Source/Runtime/Core/Private/Apple/AppleContactManager.cpp, строка 62 · function

```
TArray<FAppleContactManager::FAppleContact> FAppleContactManager::GetAllContacts()
```

AST с фрагментами · строки 62–134

```
64 Если (!HaveContactAccessAuthorization())
66   Вызывает UE_LOGF(LogAppleContactManager, Warning, "HaveContactAccessAuthorization() returned false and thus GetAllContacts will likely fail. Did you call RequestContactAccess before GetAllContacts? Do you have a NSContactsUsageDescription string in your plist?")
71 Объявляет — NSArray* Keys = @[CNContactFamilyNameKey, CNContactGivenNameKey, CNContactNicknameKey, CNContactEmailAddressesKey, CNContactPhoneNumbersKey]; NSPredicate* Predicate = [NSPredicate predicateWithValue: true]; NSError* Error = nil;
78 Объявляет — NSArray* CNContacts = [ContactStore unifiedContactsMatchingPredicate:Predicate keysToFetch:Keys error:&Error]; TArray<FAppleContact> ReturnValue;
81 Если (CNContacts)
83   Цикл — for (CNContact* Contact in CNContacts) { FAppleContact AppleContact { .FamilyName = Contact.familyName, .GivenName = Contact.givenName, .NickName = Contact.nickname }; for (CNLabeledValue* Label in Contact.phoneNumbers) { NSString* Phone = [Label.value stringValue]; if ([Phone length] > 0) { FLabeledContactValue LabeledPhone { .Type = GetContactTypeForString(Label.label, true), .Value = Phone }; AppleContact.PhoneNumbers.Add(LabeledPhone); } } for (CNLabeledValue* Label in Contact.emailAddresses) { NSString* EmailAddress = [Label.value stringValue]; if ([EmailAddress length] > 0)
112     Объявляет — FLabeledContactValue LabeledEmail { .Type = GetContactTypeForString(Label.label, false), .Value = EmailAddress };
118     Вызывает AppleContact.EmailAddresses.Add(LabeledEmail)
122 Вызывает ReturnValue.Add(AppleContact)
```

<a id="sym-1188073"></a>

## AllocWithZoneInterposer

Source/Runtime/Core/Private/Apple/AppleLLM.cpp, строка 36 · function

```
id AllocWithZoneInterposer(id Obj,SEL Sel,struct _NSZone * Zone)
```

AST с фрагментами · строки 36–46

```
38 Объявляет — id Result = AllocWithZoneOriginal(Obj, Sel, Zone);
40 Если (Result)
42   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Result, class_getInstanceSize([Result class]), (ELLMTag)ELLMTagApple::ObjectiveC, ELLMAllocType::System))
45 Возвращает Result
```

<a id="sym-1188074"></a>

## DeallocInterposer

Source/Runtime/Core/Private/Apple/AppleLLM.cpp, строка 48 · function

```
void DeallocInterposer(id Obj,SEL Sel)
```

AST · строки 48–55

```
50 Если (Obj)
52   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Obj, ELLMAllocType::System))
54 Вызывает DeallocOriginal(Obj, Sel)
```

<a id="sym-1188075"></a>

## NSAllocateObjectPtrInterposer

Source/Runtime/Core/Private/Apple/AppleLLM.cpp, строка 59 · function

```
id NSAllocateObjectPtrInterposer(Class aClass,NSUInteger extraBytes,NSZone * zone)
```

AST с фрагментами · строки 59–68

```
61 Объявляет — id Result = NSAllocateObjectPtr(aClass, extraBytes, zone);
62 Если (Result)
64   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Result, class_getInstanceSize([Result class]), (ELLMTag)ELLMTagApple::ObjectiveC, ELLMAllocType::System))
67 Возвращает Result
```

<a id="sym-1188076"></a>

## _os_object_alloc_realizedInterposer

Source/Runtime/Core/Private/Apple/AppleLLM.cpp, строка 71 · function

```
id _os_object_alloc_realizedInterposer(Class aClass,size_t size)
```

AST с фрагментами · строки 71–80

```
73 Объявляет — id Result = _os_object_alloc_realizedPtr(aClass, size);
74 Если (Result)
76   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Result, class_getInstanceSize([Result class]), (ELLMTag)ELLMTagApple::ObjectiveC, ELLMAllocType::System))
79 Возвращает Result
```

<a id="sym-1188077"></a>

## NSDeallocateObjectInterposer

Source/Runtime/Core/Private/Apple/AppleLLM.cpp, строка 84 · function

```
void NSDeallocateObjectInterposer(id Obj)
```

AST · строки 84–91

```
86 Если (Obj)
88   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Obj, ELLMAllocType::System))
90 Вызывает NSDeallocateObjectPtr(Obj)
```

<a id="sym-1188078"></a>

## AppleLLM::Initialise

Source/Runtime/Core/Private/Apple/AppleLLM.cpp, строка 96 · function

```
void AppleLLM::Initialise()
```

AST · строки 96–107

```
98 Объявляет — int32 TagCount = sizeof(ELLMTagNamesApple) / sizeof(FLLMTagInfoApple);
100 Цикл — for (int32 Index = 0; Index < TagCount; ++Index)
102   Объявляет — int32 Tag = (int32)ELLMTag::PlatformTagStart + Index;
103   Объявляет — const FLLMTagInfoApple& TagInfo = ELLMTagNamesApple[Index];
105   Вызывает FLowLevelMemTracker::Get().RegisterPlatformTag(Tag, TagInfo.Name, TagInfo.StatName, TagInfo.SummaryStatName)
```

<a id="sym-1188079"></a>

## proc_pid_rusage

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 29 · prototype

```
int proc_pid_rusage(int pid,int flavor,rusage_info_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188080"></a>

## NSStringFromSelector

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 73 · prototype

```
NSLog (@"Selector %@ sent to deallocated instance %p of class %@",,self,OriginalClass) NSStringFromSelector(sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188081"></a>

## abort

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 74 · prototype

```
abort()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 753](symbols-1223.md#sym-1222966) · [строка 765](symbols-1223.md#sym-1222967) · [строка 777](symbols-1223.md#sym-1222968)

<a id="sym-1188082"></a>

## FMemory::Memzero

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 114 · prototype

```
FMemory::Memzero(Mem,Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-1188.md#sym-1187406) · [строка 1047](symbols-1188.md#sym-1187716) · [строка 1301](symbols-1188.md#sym-1187726) · [строка 1498](symbols-1188.md#sym-1187737)

<a id="sym-1188083"></a>

## object_setClass

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 118 · prototype

```
object_setClass(Obj,NewClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188084"></a>

## objc_destructInstance

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 128 · prototype

```
objc_destructInstance(self)
```

Комментарий исходника

```
First call the destructor and then release the memory - like C++ placement new/delete
```

<a id="sym-1188085"></a>

## FMemory::Free

Source/Runtime/Core/Private/Apple/AppleMemoryObject.cpp, строка 143 · prototype

```
FMemory::Free(self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 800](symbols-1187.md#sym-1186941) · [строка 358](symbols-1188.md#sym-1187017) · [строка 93](symbols-1189.md#sym-1188180) · [строка 141](symbols-1189.md#sym-1188411)

<a id="sym-1188086"></a>

## FGenericCrashContext::CleanupPlatformSpecificFiles

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 24 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void FGenericCrashContext::CleanupPlatformSpecificFiles()
```

AST · строки 24–29

```
27 Объявляет — FString CrashVideoPath = FPaths::ProjectLogDir() + TEXT("CrashVideo.avi");
28 Вызывает IFileManager::Get().Delete(*CrashVideoPath)
```

<a id="sym-1188087"></a>

## FApplePlatformCrashContext::FApplePlatformCrashContext

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 31 · function

```
FApplePlatformCrashContext::FApplePlatformCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 31–40

```
32 Инициализирует — : FGenericCrashContext(InType, InErrorMessage) , Signal(0) , Info(nullptr) , Context(nullptr)
37 Записывает в SignalDescription[ 0 ] значение 0
38 Записывает в MinidumpCallstackInfo[ 0 ] значение 0
39 Записывает в CallstackProperty[ 0 ] значение 0
```

<a id="sym-1188088"></a>

## FApplePlatformCrashContext::~FApplePlatformCrashContext

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 42 · function

```
FApplePlatformCrashContext::~FApplePlatformCrashContext()
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-1188089"></a>

## FApplePlatformCrashContext::InitFromSignal

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 47 · function

```
void FApplePlatformCrashContext::InitFromSignal(int32 InSignal,siginfo_t * InInfo,void * InContext)
```

AST с фрагментами · строки 47–84

```
49 Записывает в Signal значение InSignal
50 Записывает в Info значение InInfo
51 Записывает в ErrorFrame значение InInfo->si_addr
52 Записывает в Context значение reinterpret_cast< ucontext_t* >( InContext )
54 Операция — #define HANDLE_CASE(a,b) case a: FCStringAnsi::Strncpy(SignalDescription, #a ": " b, UE_ARRAY_COUNT( SignalDescription ) - 1); break;
55 Выбор ветви — switch (Signal)
57   Ветка SIGSEGV
58     Вызывает FCStringAnsi::Strncpy(SignalDescription, "SIGSEGV: invalid attempt to access memory at address 0x", UE_ARRAY_COUNT( SignalDescription ) - 1)
59     Вызывает FCStringAnsi::Strcat(SignalDescription, ItoANSI((uintptr_t)Info->si_addr, 16))
60     Выходит из ближайшего цикла или switch — break;
61   Ветка SIGBUS
62     Вызывает FCStringAnsi::Strncpy(SignalDescription, "SIGBUS: invalid attempt to access memory at address 0x", UE_ARRAY_COUNT( SignalDescription ) - 1)
63     Вызывает FCStringAnsi::Strcat(SignalDescription, ItoANSI((uintptr_t)Info->si_addr, 16))
64     Выходит из ближайшего цикла или switch — break;
65     Вызывает HANDLE_CASE(SIGINT, "program interrupted")
66     Вызывает HANDLE_CASE(SIGQUIT, "user-requested crash")
67     Вызывает HANDLE_CASE(SIGILL, "illegal instruction")
68     Вызывает HANDLE_CASE(SIGTRAP, "trace trap")
69     Вызывает HANDLE_CASE(SIGABRT, "abort() called")
70     Вызывает HANDLE_CASE(SIGFPE, "floating-point exception")
71     Вызывает HANDLE_CASE(SIGKILL, "program killed")
72     Вызывает HANDLE_CASE(SIGSYS, "non-existent system call invoked")
73     Вызывает HANDLE_CASE(SIGPIPE, "write on a pipe with no reader")
74     Вызывает HANDLE_CASE(SIGTERM, "software termination signal")
75     Вызывает HANDLE_CASE(SIGSTOP, "stop")
77   Ветка default
78     Вызывает FCStringAnsi::Strncpy(SignalDescription, "Signal ", UE_ARRAY_COUNT( SignalDescription ) - 1)
79     Вызывает FCStringAnsi::Strcat(SignalDescription, ItoANSI(Signal, 10))
80     Вызывает FCStringAnsi::Strcat(SignalDescription, " (unknown)")
81     Выходит из ближайшего цикла или switch — break;
83 Операция — #undef HANDLE_CASE
```

<a id="sym-1188090"></a>

## FApplePlatformCrashContext::ReportCrash

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 86 · function

```
int32 FApplePlatformCrashContext::ReportCrash() const
```

AST · строки 86–112

```
88 Объявляет — static bool GAlreadyCreatedMinidump = false;
91 Если ( GAlreadyCreatedMinidump == false )
93   Записывает в GAlreadyCreatedMinidump значение true
95   Объявляет — ANSICHAR* StackBuffer = const_cast<ANSICHAR*>(&MinidumpCallstackInfo[0]);
96   Записывает в *StackBuffer значение 0
99   Вызывает const_cast<FApplePlatformCrashContext*>(this)->CapturePortableCallStack(ErrorFrame, Context)
101   Вызывает FPlatformStackWalk::StackWalkAndDump( StackBuffer, UE_ARRAY_COUNT(MinidumpCallstackInfo) - 1, ErrorFrame, Context )
103   Объявляет — FString EscapedStack;
104   Вызывает AppendEscapedXMLString(EscapedStack, FString(MinidumpCallstackInfo))
105   Вызывает FCString::Strncpy(const_cast<TCHAR*>(CallstackProperty), *EscapedStack, UE_ARRAY_COUNT(CallstackProperty))
107   Вызывает FUTF8ToTCHAR_Convert::Convert(GErrorHist, UE_ARRAY_COUNT(GErrorHist) - 1, MinidumpCallstackInfo, FCStringAnsi::Strlen(MinidumpCallstackInfo))
108   Вызывает CreateExceptionInfoString(Signal, Info)
111 Возвращает 0
```

<a id="sym-1188091"></a>

## FApplePlatformCrashContext::CreateExceptionInfoString

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 114 · function

```
void FApplePlatformCrashContext::CreateExceptionInfoString(int32 Signal,siginfo_t * Info)
```

AST с фрагментами · строки 114–146

```
116 Операция — #define HANDLE_CASE(a,b) case a: FCString::Strncpy(GErrorExceptionDescription, TEXT(#a ": " b), UE_ARRAY_COUNT( SignalDescription ) - 1); break;
117 Выбор ветви — switch (Signal)
119   Ветка SIGSEGV
120     Вызывает FCString::Strncpy(GErrorExceptionDescription, TEXT("SIGSEGV: invalid attempt to access memory at address 0x"), UE_ARRAY_COUNT( SignalDescription ) - 1)
121     Вызывает FCString::Strcat(GErrorExceptionDescription, ItoTCHAR((uintptr_t)Info->si_addr, 16))
122     Выходит из ближайшего цикла или switch — break;
123   Ветка SIGBUS
124     Вызывает FCString::Strncpy(GErrorExceptionDescription, TEXT("SIGBUS: invalid attempt to access memory at address 0x"), UE_ARRAY_COUNT( SignalDescription ) - 1)
125     Вызывает FCString::Strcat(GErrorExceptionDescription, ItoTCHAR((uintptr_t)Info->si_addr, 16))
126     Выходит из ближайшего цикла или switch — break;
127     Вызывает HANDLE_CASE(SIGINT, "program interrupted")
128     Вызывает HANDLE_CASE(SIGQUIT, "user-requested crash")
129     Вызывает HANDLE_CASE(SIGILL, "illegal instruction")
130     Вызывает HANDLE_CASE(SIGTRAP, "trace trap")
131     Вызывает HANDLE_CASE(SIGABRT, "abort() called")
132     Вызывает HANDLE_CASE(SIGFPE, "floating-point exception")
133     Вызывает HANDLE_CASE(SIGKILL, "program killed")
134     Вызывает HANDLE_CASE(SIGSYS, "non-existent system call invoked")
135     Вызывает HANDLE_CASE(SIGPIPE, "write on a pipe with no reader")
136     Вызывает HANDLE_CASE(SIGTERM, "software termination signal")
137     Вызывает HANDLE_CASE(SIGSTOP, "stop")
139   Ветка default
140     Вызывает FCString::Strncpy(GErrorExceptionDescription, TEXT("Signal "), UE_ARRAY_COUNT( SignalDescription ) - 1)
141     Вызывает FCString::Strcat(GErrorExceptionDescription, ItoTCHAR(Signal, 10))
142     Вызывает FCString::Strcat(GErrorExceptionDescription, TEXT(" (unknown)"))
143     Выходит из ближайшего цикла или switch — break;
145 Операция — #undef HANDLE_CASE
```

<a id="sym-1188092"></a>

## FApplePlatformCrashContext::ConvertMinidump

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 148 · function

```
void FApplePlatformCrashContext::ConvertMinidump(char const * OutputPath,char const * InputPath)
```

Текст тела в диапазоне Ctags · строки 148–201

```
150 Директива препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS
151 Строка реализации — NSError* Error = nil;
152 Строка реализации — NSString* Path = FString(ANSI_TO_TCHAR(InputPath)).GetNSString();
153 Строка реализации — NSData* CrashData = [NSData dataWithContentsOfFile: Path options: NSMappedRead error: &Error];
154 Условие в исходнике — if (CrashData && !Error)
156 Строка реализации — PLCrashReport* CrashLog = [[PLCrashReport alloc] initWithData: CrashData error: &Error];
157 Условие в исходнике — if (CrashLog && !Error)
159 Строка реализации — NSString* Report = [PLCrashReportTextFormatter stringValueForCrashReport: CrashLog withTextFormat: PLCrashReportTextFormatiOS];
160 Строка реализации — FString CrashDump = FString(Report);
161 Строка реализации — [Report writeToFile: Path atomically: YES encoding: NSUTF8StringEncoding error: &Error];
163 Альтернативная ветвь — else
165 Строка реализации — NSLog(@"****UE5 %@", [Error localizedDescription]);
167 Строка реализации — [CrashLog release];
169 Альтернативная ветвь — else
171 Строка реализации — NSLog(@"****UE5 %@", [Error localizedDescription]);
173 Строка реализации — int ReportFile = open(OutputPath, O_CREAT|O_WRONLY, 0766);
174 Строка реализации — int DumpFile = open(InputPath, O_RDONLY, 0766);
175 Условие в исходнике — if (ReportFile != -1 && DumpFile != -1)
177 Строка реализации — char Data[PATH_MAX];
179 Строка реализации — int Bytes = 0;
180 Условие цикла — while((Bytes = read(DumpFile, Data, PATH_MAX)) > 0)
182 Строка реализации — write(ReportFile, Data, Bytes);
185 Строка реализации — close(DumpFile);
186 Строка реализации — close(ReportFile);
188 Строка реализации — unlink(InputPath);
192 Условие в исходнике — if (DumpFile != -1)
194 Строка реализации — close(DumpFile);
196 Условие в исходнике — if (ReportFile != -1)
198 Строка реализации — close(ReportFile);
200 Директива препроцессора — #endif
```

<a id="sym-1188093"></a>

## FApplePlatformCrashContext::WriteLine

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 203 · function

```
void FApplePlatformCrashContext::WriteLine(int ReportFile,const ANSICHAR * Line)
```

AST · строки 203–214

```
205 Если ( Line != nullptr )
207   Объявляет — int64 StringBytes = FCStringAnsi::Strlen(Line);
208   Вызывает write(ReportFile, Line, StringBytes)
212 Объявляет — static ANSICHAR WindowsTerminator[] = "\r\n";
213 Вызывает write(ReportFile, WindowsTerminator, 2)
```

<a id="sym-1188094"></a>

## FApplePlatformCrashContext::WriteUTF16String

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 216 · function

```
void FApplePlatformCrashContext::WriteUTF16String(int ReportFile,const TCHAR * UTFString4BytesChar,uint32 NumChars)
```

AST · строки 216–232

```
218 Вызывает check(UTFString4BytesChar != NULL || NumChars == 0)
219 Операция — static_assert(sizeof(TCHAR) == 4 || sizeof(TCHAR) == 2, "Unexpected platform TCHAR size. Revisit this function.");
221 Если (sizeof(TCHAR) == 4)
223   Цикл — for (uint32 Idx = 0; Idx < NumChars; ++Idx)
225     Вызывает write(ReportFile, &UTFString4BytesChar[Idx], 2)
228 Иначе
230   Вызывает write(ReportFile, UTFString4BytesChar, NumChars * 2)
```

<a id="sym-1188095"></a>

## FApplePlatformCrashContext::WriteUTF16String

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 234 · function

```
void FApplePlatformCrashContext::WriteUTF16String(int ReportFile,const TCHAR * UTFString4BytesChar)
```

AST · строки 234–238

```
236 Объявляет — uint32 NumChars = FCString::Strlen(UTFString4BytesChar);
237 Вызывает WriteUTF16String(ReportFile, UTFString4BytesChar, NumChars)
```

<a id="sym-1188096"></a>

## FApplePlatformCrashContext::WriteLine

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 240 · function

```
void FApplePlatformCrashContext::WriteLine(int ReportFile,const TCHAR * Line)
```

AST · строки 240–251

```
242 Если ( Line != nullptr )
244   Объявляет — int64 NumChars = FCString::Strlen(Line);
245   Вызывает WriteUTF16String(ReportFile, Line, NumChars)
249 Объявляет — static TCHAR WindowsTerminator[] = TEXT("\r\n");
250 Вызывает WriteUTF16String(ReportFile, WindowsTerminator, 2)
```

<a id="sym-1188097"></a>

## FApplePlatformCrashContext::ItoANSI

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 253 · function

```
ANSICHAR * FApplePlatformCrashContext::ItoANSI(uint64 Val,uint64 Base,uint32 Len)
```

AST · строки 253–280

```
255 Объявляет — static ANSICHAR InternalBuffer[64] = {0};
257 Объявляет — uint64 i = 62;
258 Объявляет — int32 pad = Len;
260 Если (Val)
262   Цикл — for(; Val && i ; --i, Val /= Base, --pad)
264     Записывает в InternalBuffer[i] значение "0123456789abcdef"[Val % Base]
267 Иначе
269   Записывает в InternalBuffer[i--] значение '0'
270   Операция — --pad
273 Цикл с условием — while(pad > 0)
275   Записывает в InternalBuffer[i--] значение '0'
276   Операция — --pad
279 Возвращает &InternalBuffer[i+1]
```

<a id="sym-1188098"></a>

## FApplePlatformCrashContext::ItoTCHAR

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 282 · function

```
TCHAR * FApplePlatformCrashContext::ItoTCHAR(uint64 Val,uint64 Base,uint32 Len)
```

AST · строки 282–309

```
284 Объявляет — static TCHAR InternalBuffer[64] = {0};
286 Объявляет — uint64 i = 62;
287 Объявляет — int32 pad = Len;
289 Если (Val)
291   Цикл — for(; Val && i ; --i, Val /= Base, --pad)
293     Записывает в InternalBuffer[i] значение TEXT("0123456789abcdef")[Val % Base]
296 Иначе
298   Записывает в InternalBuffer[i--] значение TEXT('0')
299   Операция — --pad
302 Цикл с условием — while(pad > 0)
304   Записывает в InternalBuffer[i--] значение '0'
305   Операция — --pad
308 Возвращает &InternalBuffer[i+1]
```

<a id="sym-1188099"></a>

## FApplePlatformCrashContext::GetCallstackProperty

Source/Runtime/Core/Private/Apple/ApplePlatformCrashContext.cpp, строка 312 · function

```
const TCHAR * FApplePlatformCrashContext::GetCallstackProperty() const
```

AST · строки 312–315

```
314 Возвращает CallstackProperty
```

<a id="sym-1188100"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 97 · prototype

```
DEFINE_LOG_CATEGORY(LogInstruments)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1188101"></a>

## GetInstrumentsColor

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 126 · function

```
uint32 GetInstrumentsColor(FColor const & Color)
```

AST · строки 126–147

```
128 Объявляет — uint32 Diff[EInstrumentsColors::Max];
129 Записывает в Diff[EInstrumentsColors::Blue] значение FColor::Blue.DWColor() - Color.DWColor()
130 Записывает в Diff[EInstrumentsColors::Green] значение FColor::Green.DWColor() - Color.DWColor()
131 Записывает в Diff[EInstrumentsColors::Purple] значение FColor::Purple.DWColor() - Color.DWColor()
132 Записывает в Diff[EInstrumentsColors::Orange] значение FColor::Orange.DWColor() - Color.DWColor()
133 Записывает в Diff[EInstrumentsColors::Red] значение FColor::Red.DWColor() - Color.DWColor()
135 Объявляет — uint32 Min = 0xffffffff;
136 Объявляет — uint32 Index = 0;
137 Цикл — for(uint32 i = 0; i < EInstrumentsColors::Max; i++)
139   Если (Diff[i] < Min)
141     Записывает в Min значение Diff[i]
142     Записывает в Index значение i
146 Возвращает Index
```

<a id="sym-1188102"></a>

## GetLog

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 149 · function

```
os_log_t GetLog()
```

AST · строки 149–153

```
151 Объявляет — static os_log_t Log = os_log_create("com.epicgames.namedevents", "PointsOfInterest");
152 Возвращает Log
```

<a id="sym-1188103"></a>

## FApplePlatformDebugEvents::DebugSignPost

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 157 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FApplePlatformDebugEvents::DebugSignPost(uint16 Code,uintptr_t Arg1,uintptr_t Arg2,uintptr_t Arg3,uintptr_t Arg4)
```

AST · строки 157–163

```
159 Если (GAppleInstrumentsEvents)
161   Вызывает kdebug_signpost(Code, Arg1, Arg2, Arg3, Arg4)
```

<a id="sym-1188104"></a>

## FApplePlatformDebugEvents::DebugSignPostStart

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 165 · function

```
void FApplePlatformDebugEvents::DebugSignPostStart(uint16 Code,uintptr_t Arg1,uintptr_t Arg2,uintptr_t Arg3,uintptr_t Arg4)
```

AST · строки 165–171

```
167 Если (GAppleInstrumentsEvents)
169   Вызывает kdebug_signpost_start(Code, Arg1, Arg2, Arg3, Arg4)
```

<a id="sym-1188105"></a>

## FApplePlatformDebugEvents::DebugSignPostEnd

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 173 · function

```
void FApplePlatformDebugEvents::DebugSignPostEnd(uint16 Code,uintptr_t Arg1,uintptr_t Arg2,uintptr_t Arg3,uintptr_t Arg4)
```

AST · строки 173–179

```
175 Если (GAppleInstrumentsEvents)
177   Вызывает kdebug_signpost_end(Code, Arg1, Arg2, Arg3, Arg4)
```

<a id="sym-1188106"></a>

## FApplePlatformDebugEvents::GetEventStack

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 183 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FAppleDebugEvent> * FApplePlatformDebugEvents::GetEventStack()
```

AST · строки 183–193

```
185 Объявляет — TArray<FAppleDebugEvent>* Current = (TArray<FAppleDebugEvent>*)FPlatformTLS::GetTlsValue(TLSSlot);
186 Если (!Current)
188   Записывает в Current значение new TArray<FAppleDebugEvent>
189   Вызывает FPlatformTLS::SetTlsValue(TLSSlot, Current)
191 Вызывает check(Current)
192 Возвращает Current
```

<a id="sym-1188107"></a>

## FApplePlatformDebugEvents::GetEventCode

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 195 · function

```
uint16 FApplePlatformDebugEvents::GetEventCode(FString String)
```

AST · строки 195–244

```
198 Объявляет — uint16 Code = 1;
200 Если (String.StartsWith(TEXT("Frame")))
202   Записывает в String значение TEXT("Frame")
204 Иначе
204   Если (String.StartsWith(TEXT("PerObject")))
206     Записывает в String значение TEXT("PerObject")
208   Иначе
208     Если (String.StartsWith(TEXT("PreShadow")))
210       Записывает в String значение TEXT("PreShadow")
213 Объявляет — uint32 Hash = GetTypeHash(String);
215 Объявляет — static FRWLock RWMutex;
216 Объявляет — static TMap<uint32, uint16> Names;
218 Объявляет — FRWScopeLock Lock(RWMutex, SLT_ReadOnly);
219 Объявляет — uint16* CodePtr = Names.Find(Hash);
220 Если (CodePtr)
222   Записывает в Code значение *CodePtr
225 Если (!CodePtr)
227   Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
228   Записывает в CodePtr значение Names.Find(Hash)
229   Если (CodePtr)
231     Записывает в Code значение *CodePtr
233   Иначе
235     Записывает в Code значение (uint16)Names.Num() + 1
236     Вызывает check(Code < 16384)
237     Вызывает Names.Add(Hash, Code)
238     Вызывает UE_LOGF(LogInstruments, Display, "New Event Code: %u : %ls", (uint32)Code, *String)
243 Возвращает Code
```

<a id="sym-1188108"></a>

## AppleBeginNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 246 · function

```
void AppleBeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST с фрагментами · строки 246–261

```
248 Если (GAppleInstrumentsEvents)
250   Объявляет — NSString* String = [FString(Text).GetNSString() retain];
252   Объявляет — FAppleDebugEvent Event;
253   Записывает в Event.Tag значение Text
254   Записывает в Event.Code значение os_signpost_id_generate(GetLog())
255   Записывает в Event.Destructor значение Block_copy
```

<a id="sym-1188109"></a>

## FApplePlatformDebugEvents::BeginNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 263 · function

```
void FApplePlatformDebugEvents::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 263–266

```
265 Вызывает AppleBeginNamedEvent(Color, TCHAR_TO_ANSI(Text))
```

<a id="sym-1188110"></a>

## FApplePlatformDebugEvents::BeginNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 268 · function

```
void FApplePlatformDebugEvents::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

Передаёт управление AppleBeginNamedEvent с аргументами Color, Text. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает AppleBeginNamedEvent(Color, Text)
```

<a id="sym-1188111"></a>

## FApplePlatformDebugEvents::EndNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformDebugEvents.cpp, строка 273 · function

```
void FApplePlatformDebugEvents::EndNamedEvent()
```

AST · строки 273–291

```
275 Если (GAppleInstrumentsEvents)
277   Объявляет — TArray<FAppleDebugEvent>* Stack = GetEventStack();
278   Вызывает check(Stack)
279   Если (Stack->Num() == 0)
284     Завершает вызов без значения
286   Объявляет — FAppleDebugEvent Last = Stack->Last();
287   Вызывает Stack->RemoveAt(Stack->Num() - 1)
288   Вызывает Last.Destructor()
289   Вызывает Block_release(Last.Destructor)
```

<a id="sym-1188112"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogApplePlatformFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1188113"></a>

## __anoncb7c5dc30111::MacStatToUEFileData

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 41 · function

```
FFileStatData __anoncb7c5dc30111::MacStatToUEFileData(struct stat & FileInfo)
```

AST · строки 41–59

```
43 Объявляет — const bool bIsDirectory = S_ISDIR(FileInfo.st_mode);
45 Объявляет — int64 FileSize = -1;
46 Если (!bIsDirectory)
48   Записывает в FileSize значение FileInfo.st_size
51 Возвращает FFileStatData( MacEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_ctime)), MacEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_atime)), MacEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_mtime)), FileSize, bIsDirectory, !(FileInfo.st_mode & S_IWUSR) )
```

<a id="sym-1188114"></a>

## FAppleFileRegistry::FAppleFileRegistry

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 67 · function

```
FAppleFileRegistry::FAppleFileRegistry()
```

AST · строки 67–70

```
68 Инициализирует — : FFileHandleRegistry(192)
69 Пустое тело функции.
```

<a id="sym-1188115"></a>

## FAppleFileRegistry::PlatformInitialOpenFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 73 · prototype

```
FRegisteredFileHandle * FAppleFileRegistry::PlatformInitialOpenFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188173)

<a id="sym-1188116"></a>

## FAppleFileRegistry::PlatformReopenFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 74 · prototype

```
bool FAppleFileRegistry::PlatformReopenFile(FRegisteredFileHandle * Handle)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188174)

<a id="sym-1188117"></a>

## FAppleFileRegistry::PlatformCloseFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 75 · prototype

```
void FAppleFileRegistry::PlatformCloseFile(FRegisteredFileHandle * Handle)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188175)

<a id="sym-1188118"></a>

## AppleOpenCommon

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 79 · prototype

```
int32 AppleOpenCommon(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188171)

<a id="sym-1188119"></a>

## AppleCloseCommon

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 80 · prototype

```
void AppleCloseCommon(int32 FileHandle)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188172)

<a id="sym-1188120"></a>

## FFileHandleApple::FFileHandleApple

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 87 · function

```
FFileHandleApple::FFileHandleApple(int32 InFileHandle,const TCHAR * InFilename,bool bIsReadOnly)
```

AST · строки 87–103

```
88 Инициализирует — : FileHandle(InFileHandle) , Filename(InFilename) , FileOffset(0) , FileSize(0) , bReadOnly(bIsReadOnly)
94 Вызывает check(FileHandle > -1)
97 Если (bIsReadOnly)
99   Объявляет — struct stat FileInfo;
100   Вызывает fstat(FileHandle, &FileInfo)
101   Записывает в FileSize значение FileInfo.st_size
```

<a id="sym-1188121"></a>

## FFileHandleApple::~FFileHandleApple

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 105 · function

```
FFileHandleApple::~FFileHandleApple()
```

AST · строки 105–124

```
107 Если (bReadOnly)
109   Вызывает GFileRegistry.UnTrackAndCloseFile(this)
111 Иначе
113   Объявляет — int Result = fsync(FileHandle);
114   Если (Result < 0)
116     Вызывает UE_LOGF(LogApplePlatformFile, Error, "Failed to properly flush writable file with errno: %d: %ls", errno, UTF8_TO_TCHAR(strerror(errno)))
120   Вызывает AppleCloseCommon(FileHandle)
123 Записывает в FileHandle значение -1
```

<a id="sym-1188122"></a>

## FFileHandleApple::Tell

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 126 · function

```
int64 FFileHandleApple::Tell()
```

AST · строки 126–137

```
128 Если (bReadOnly)
130   Возвращает FileOffset
132 Иначе
134   Вызывает check(IsValid())
135   Возвращает lseek(FileHandle, 0, SEEK_CUR)
```

<a id="sym-1188123"></a>

## FFileHandleApple::Seek

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 139 · function

```
bool FFileHandleApple::Seek(int64 NewPosition)
```

AST · строки 139–153

```
141 Вызывает check(NewPosition >= 0)
143 Если (bReadOnly)
145   Записывает в FileOffset значение NewPosition >= FileSize ? FileSize - 1 : NewPosition
146   Возвращает true
148 Иначе
150   Вызывает check(IsValid())
151   Возвращает lseek(FileHandle, NewPosition, SEEK_SET) != -1
```

<a id="sym-1188124"></a>

## FFileHandleApple::SeekFromEnd

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 155 · function

```
bool FFileHandleApple::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 155–169

```
157 Вызывает check(NewPositionRelativeToEnd <= 0)
159 Если (bReadOnly)
161   Записывает в FileOffset значение (NewPositionRelativeToEnd >= FileSize) ? 0 : ( FileSize + NewPositionRelativeToEnd - 1 )
162   Возвращает true
164 Иначе
166   Вызывает check(IsValid())
167   Возвращает lseek(FileHandle, NewPositionRelativeToEnd, SEEK_END) != -1
```

<a id="sym-1188125"></a>

## FFileHandleApple::Read

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 171 · function

```
bool FFileHandleApple::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 171–202

```
173 Если (bReadOnly)
176   Объявляет — FFileHandleRegistryReadTracker TrackRead(GFileRegistry, *this, true);
177   Если (!TrackRead.IsValid() || FileOffset >= FileSize)
179     Возвращает false
183   Если (lseek(FileHandle, FileOffset, SEEK_SET) == -1)
185     Возвращает false
187   Объявляет — int64 BytesRead = ReadInternal(Destination, BytesToRead);
188   Обновляет FileOffset операцией += с BytesRead
189   Возвращает BytesRead == BytesToRead || FileOffset == FileSize
191 Иначе
193   Объявляет — int64 Pos = Tell();
194   Объявляет — int64 BytesRead = ReadInternal(Destination, BytesToRead);
195   Если (BytesRead != BytesToRead)
198     Возвращает BytesRead > 0 && (Pos + BytesRead) == Size()
200   Возвращает true
```

<a id="sym-1188126"></a>

## FFileHandleApple::ReadAt

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 204 · function

```
bool FFileHandleApple::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST с фрагментами · строки 204–252

```
206 Если (BytesToRead < 0 || Offset < 0)
208   Возвращает false
211 Если (BytesToRead == 0)
213   Возвращает true
216 Объявляет — FFileHandleRegistryReadTracker TrackRead(GFileRegistry, *this, true);
217 Если (bReadOnly && !TrackRead.IsValid())
219   Возвращает false
222 Объявляет — int64 TotalBytesRead = 0;
223 Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, Offset);
224 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(this, FileHandle, Offset, BytesToRead)
225 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_END_READ(this, TotalBytesRead); }
230 Тело цикла — do
232   Объявляет — size_t BytesToRead32 = static_cast<size_t>(FMath::Min<int64>(READWRITE_SIZE, BytesToRead));
233   Объявляет — ssize_t BytesRead = pread(FileHandle, Destination, BytesToRead32, Offset);
235   Если (BytesRead == -1 && errno == EINTR)
237     Переходит к следующей итерации — continue;
239   Если (BytesRead <= 0)
241     Возвращает false
244   Обновляет TotalBytesRead операцией += с BytesRead
245   Обновляет Offset операцией += с BytesRead
246   Обновляет BytesToRead операцией -= с BytesRead
247   Обновляет Destination операцией += с BytesRead
230 Условие продолжения — (BytesToRead > 0)
251 Возвращает true
```

<a id="sym-1188127"></a>

## FFileHandleApple::Write

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 254 · function

```
bool FFileHandleApple::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 254–282

```
256 Вызывает check(IsValid())
257 Вызывает TRACE_PLATFORMFILE_BEGIN_WRITE(this, FileHandle, 0, BytesToWrite)
258 Объявляет — int64 TotalBytesWritten = 0;
259 Цикл с условием — while (BytesToWrite > 0)
261   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToWrite);
262   Вызывает check(Source)
263   Объявляет — int64 BytesWritten = write(FileHandle, Source, ThisSize);
264   Если (BytesWritten <= 0)
266     Если (errno == EINTR)
268       Переходит к следующей итерации — continue;
270     Иначе
272       Вызывает TRACE_PLATFORMFILE_END_WRITE(this, TotalBytesWritten)
273       Возвращает false
276   Обновляет TotalBytesWritten операцией += с BytesWritten
277   Обновляет Source операцией += с BytesWritten
278   Обновляет BytesToWrite операцией -= с BytesWritten
280 Вызывает TRACE_PLATFORMFILE_END_WRITE(this, TotalBytesWritten)
281 Возвращает true
```

<a id="sym-1188128"></a>

## FFileHandleApple::Flush

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 283 · function

```
bool FFileHandleApple::Flush(const bool bFullFlush=false)
```

AST · строки 283–303

```
285 Вызывает check(IsValid())
287 Если (bReadOnly)
289   Возвращает false
292 Если (bFullFlush)
296   Если (fcntl(FileHandle, F_FULLFSYNC) == 0)
298     Возвращает true
302 Возвращает fsync(FileHandle) == 0
```

<a id="sym-1188129"></a>

## FFileHandleApple::Truncate

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 305 · function

```
bool FFileHandleApple::Truncate(int64 NewSize)
```

AST · строки 305–316

```
307 Вызывает check(IsValid())
309 Если (bReadOnly)
311   Возвращает false
313 Объявляет — int Result = 0;
314 Тело цикла — do
314   Записывает в Result значение ftruncate(FileHandle, NewSize)
314 Условие продолжения — (Result < 0 && errno == EINTR)
315 Возвращает Result == 0
```

<a id="sym-1188130"></a>

## FFileHandleApple::Size

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 317 · function

```
int64 FFileHandleApple::Size()
```

AST · строки 317–329

```
319 Если (bReadOnly)
321   Возвращает FileSize
323 Иначе
325   Объявляет — struct stat FileInfo;
326   Вызывает fstat(FileHandle, &FileInfo)
327   Возвращает FileInfo.st_size
```

<a id="sym-1188131"></a>

## FFileHandleApple::ReadInternal

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 333 · function

```
int64 FFileHandleApple::ReadInternal(uint8 * Destination,int64 BytesToRead)
```

AST с фрагментами · строки 333–371

```
335 Вызывает check(IsValid())
336 Объявляет — int64 MaxReadSize = READWRITE_SIZE;
338 Объявляет — int64 TotalBytesRead = 0;
339 Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, FileOffset);
340 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(this, FileHandle, FileOffset, BytesToRead)
341 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_END_READ(this, TotalBytesRead); }
346 Цикл с условием — while (BytesToRead)
348   Вызывает check(BytesToRead >= 0)
349   Объявляет — int64 ThisSize = FMath::Min<int64>(MaxReadSize, BytesToRead);
350   Вызывает check(Destination)
351   Объявляет — int64 ThisRead = read(FileHandle, Destination, ThisSize);
352   Если (ThisRead == -1)
355     Если (errno == EINVAL && MaxReadSize > 1024)
357       Обновляет MaxReadSize операцией /= с 2
358       Переходит к следующей итерации — continue;
360     Возвращает TotalBytesRead
362   Обновляет TotalBytesRead операцией += с ThisRead
363   Если (ThisRead != ThisSize)
365     Возвращает TotalBytesRead
367   Обновляет Destination операцией += с ThisSize
368   Обновляет BytesToRead операцией -= с ThisSize
370 Возвращает TotalBytesRead
```

<a id="sym-1188132"></a>

## FFileHandleApple::IsValid

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 388 · function

```
bool FFileHandleApple::IsValid()
```

Результат определяет оператор != для левого операнда FileHandle и правого операнда -1.

AST · строки 388–391

```
390 Возвращает FileHandle != -1
```

<a id="sym-1188133"></a>

## FMappedFileRegion::FMappedFileRegion

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 405 · function

```
FMappedFileRegion::FMappedFileRegion(const uint8 * InMappedPtr,const uint8 * InAlignedPtr,size_t InMappedSize,uint64 InAlignedSize,const FString & InDebugFilename,size_t InDebugOffsetIntoFile,class FMappedFileHandle * InParent)
```

AST · строки 405–411

```
406 Инициализирует — : IMappedFileRegion(InMappedPtr, InMappedSize, InDebugFilename, InDebugOffsetIntoFile) , Parent(InParent) , AlignedPtr(InAlignedPtr) , AlignedSize(InAlignedSize)
410 Пустое тело функции.
```

<a id="sym-1188134"></a>

## FMappedFileRegion::~FMappedFileRegion

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 413 · prototype

```
FMappedFileRegion::~FMappedFileRegion()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188140)

<a id="sym-1188135"></a>

## FMappedFileRegion::PreloadHint

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 415 · function

```
void FMappedFileRegion::PreloadHint(int64 PreloadOffset=0,int64 BytesToPreload=MAX_int64)
```

AST · строки 415–430

```
417 Объявляет — int64 Size = GetMappedSize();
418 Объявляет — const uint8* Ptr = GetMappedPtr();
419 Объявляет — int32 FoolTheOptimizer = 0;
420 Цикл с условием — while (Size > 0)
422   Обновляет FoolTheOptimizer операцией += с Ptr[0]
423   Обновляет Size операцией -= с 4096
424   Обновляет Ptr операцией += с 4096
426 Если (FoolTheOptimizer == 0xbadf00d)
428   Вызывает FPlatformProcess::Sleep(0.0f)
```

<a id="sym-1188136"></a>

## FMappedFileHandle::FMappedFileHandle

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 443 · function

```
FMappedFileHandle::FMappedFileHandle(int InFileHandle,int64 FileSize,const FString & InFilename)
```

AST · строки 443–452

```
444 Инициализирует — : IMappedFileHandle(FileSize) , MappedPtr(nullptr) #if !UE_BUILD_SHIPPING , Filename(InFilename) #endif , NumOutstandingRegions(0) , FileHandle(InFileHandle)
451 Пустое тело функции.
```

<a id="sym-1188137"></a>

## FMappedFileHandle::~FMappedFileHandle

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 454 · function

```
FMappedFileHandle::~FMappedFileHandle()
```

AST с фрагментами · строки 454–468

```
457 Вызывает UE_CLOG( NumOutstandingRegions.load(std::memory_order_relaxed), LogHAL, #if UE_BUILD_SHIPPING Error, #else Fatal, #endif TEXT("Cleaning mapped file with alive mapped regions: %s"), *Filename)
467 Вызывает close(FileHandle)
```

<a id="sym-1188138"></a>

## FMappedFileHandle::MapRegion

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 470 · function

```
IMappedFileRegion * FMappedFileHandle::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 470–508

```
472 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::PlatformMMIO)
473 Вызывает check(Offset < GetFileSize())
474 Записывает в BytesToMap значение FMath::Min<int64>(BytesToMap, GetFileSize() - Offset)
475 Вызывает check(BytesToMap > 0)
477 Объявляет — const int64 AlignedOffset = AlignDown(Offset, FileMappingAlignment);
479 Объявляет — const int64 AlignedSize = Align(BytesToMap + Offset - AlignedOffset, FileMappingAlignment);
481 Объявляет — int Protection = PROT_READ;
482 Объявляет — int InternalFlags = 0;
483 Если (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EFileWritable))
485   Обновляет Protection операцией |= с PROT_WRITE
486   Обновляет InternalFlags операцией |= с MAP_SHARED
488 Иначе
490   Обновляет InternalFlags операцией |= с MAP_PRIVATE
493 Объявляет — const uint8* AlignedMapPtr = (const uint8 *)mmap(NULL, AlignedSize, Protection, InternalFlags, FileHandle, AlignedOffset);
494 Если (AlignedMapPtr == (const uint8*)-1 || AlignedMapPtr == nullptr)
496   Вызывает UE_LOGF(LogHAL, Warning, "Failed to map memory %ls, error is %d, aligned size = %lld, aligned offset = %lld, internal flags = %d", *Filename, errno, AlignedSize, AlignedOffset, InternalFlags)
497   Возвращает nullptr
499 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, AlignedMapPtr, AlignedSize))
502 Объявляет — const uint8* MapPtr = AlignedMapPtr + Offset - AlignedOffset;
503 Объявляет — FMappedFileRegion* Result = new FMappedFileRegion(MapPtr, AlignedMapPtr, BytesToMap, AlignedSize, Filename, Offset, this);
505 Вызывает NumOutstandingRegions.fetch_add(1, std::memory_order_relaxed)
507 Возвращает Result
```

<a id="sym-1188139"></a>

## FMappedFileHandle::UnMap

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 510 · function

```
void FMappedFileHandle::UnMap(FMappedFileRegion * Region)
```

AST · строки 510–520

```
512 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::PlatformMMIO)
514 Объявляет — int32 OldNumOutstandingRegions = NumOutstandingRegions.fetch_sub(1, std::memory_order_relaxed);
515 Вызывает check(OldNumOutstandingRegions > 0)
517 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, (void*)Region->AlignedPtr))
518 Объявляет — int Res = munmap((void*)Region->AlignedPtr, Region->AlignedSize);
519 Вызывает checkf(Res == 0, TEXT("Failed to unmap, error is %d, errno is %d [params: %llx, %lld]"), Res, errno, MappedPtr, GetFileSize())
```

<a id="sym-1188140"></a>

## FMappedFileRegion::~FMappedFileRegion

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 523 · function

```
FMappedFileRegion::~FMappedFileRegion()
```

Передаёт управление Parent->UnMap с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает Parent->UnMap(this)
```

<a id="sym-1188141"></a>

## FApplePlatformFile::NormalizeFilename

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 531 · function

```
FString FApplePlatformFile::NormalizeFilename(const TCHAR * Filename)
```

AST · строки 531–536

```
533 Объявляет — FString Result(Filename);
534 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
535 Возвращает Result
```

<a id="sym-1188142"></a>

## FApplePlatformFile::NormalizeDirectory

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 537 · function

```
FString FApplePlatformFile::NormalizeDirectory(const TCHAR * Directory)
```

AST · строки 537–542

```
539 Объявляет — FString Result(Directory);
540 Вызывает Result.ReplaceInline(TEXT("\\"), TEXT("/"), ESearchCase::CaseSensitive)
541 Возвращает Result
```

<a id="sym-1188143"></a>

## FApplePlatformFile::FileExists

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 544 · function

```
bool FApplePlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 544–552

```
546 Объявляет — struct stat FileInfo;
547 Если (Stat(Filename, &FileInfo) != -1)
549   Возвращает S_ISREG(FileInfo.st_mode)
551 Возвращает false
```

<a id="sym-1188144"></a>

## FApplePlatformFile::FileSize

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 553 · function

```
int64 FApplePlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 553–568

```
555 Объявляет — struct stat FileInfo;
556 Записывает в FileInfo.st_size значение -1
557 Если (Stat(Filename, &FileInfo) != 0)
559   Возвращает -1
563 Если (S_ISDIR(FileInfo.st_mode))
565   Записывает в FileInfo.st_size значение -1
567 Возвращает FileInfo.st_size
```

<a id="sym-1188145"></a>

## FApplePlatformFile::DeleteFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 569 · function

```
bool FApplePlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 569–572

```
571 Возвращает unlink(TCHAR_TO_UTF8(*NormalizeFilename(Filename))) == 0
```

<a id="sym-1188146"></a>

## FApplePlatformFile::IsReadOnly

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 573 · function

```
bool FApplePlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 573–584

```
575 Если (access(TCHAR_TO_UTF8(*NormalizeFilename(Filename)), F_OK) == -1)
577   Возвращает false
579 Если (access(TCHAR_TO_UTF8(*NormalizeFilename(Filename)), W_OK) == -1)
581   Возвращает errno == EACCES
583 Возвращает false
```

<a id="sym-1188147"></a>

## FApplePlatformFile::MoveFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 585 · function

```
bool FApplePlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 585–598

```
587 Объявляет — int32 Result = rename(TCHAR_TO_UTF8(*NormalizeFilename(From)), TCHAR_TO_UTF8(*NormalizeFilename(To)));
588 Если (Result == -1 && errno == EXDEV)
591   Если (CopyFile(To, From))
593     Вызывает DeleteFile(From)
594     Записывает в Result значение 0
597 Возвращает Result != -1
```

<a id="sym-1188148"></a>

## FApplePlatformFile::SetReadOnly

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 599 · function

```
bool FApplePlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 599–615

```
601 Объявляет — struct stat FileInfo;
602 Если (Stat(Filename, &FileInfo) == 0)
604   Если (bNewReadOnlyValue)
606     Обновляет FileInfo.st_mode операцией &= с ~S_IWUSR
608   Иначе
610     Обновляет FileInfo.st_mode операцией |= с S_IWUSR
612   Возвращает chmod(TCHAR_TO_UTF8(*NormalizeFilename(Filename)), FileInfo.st_mode) == 0
614 Возвращает false
```

<a id="sym-1188149"></a>

## FApplePlatformFile::GetTimeStamp

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 618 · function

```
FDateTime FApplePlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 618–631

```
621 Объявляет — struct stat FileInfo;
622 Если (Stat(Filename, &FileInfo) != 0)
624   Возвращает FDateTime::MinValue()
628 Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_mtime);
629 Возвращает MacEpoch + TimeSinceEpoch
```

<a id="sym-1188150"></a>

## FApplePlatformFile::SetTimeStamp

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 633 · function

```
void FApplePlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

AST · строки 633–647

```
636 Объявляет — struct stat FileInfo;
637 Если (Stat(Filename, &FileInfo) != 0)
639   Завершает вызов без значения
643 Объявляет — struct utimbuf Times;
644 Записывает в Times.actime значение FileInfo.st_atime
645 Записывает в Times.modtime значение (time_t)(DateTime - MacEpoch).GetTotalSeconds()
646 Вызывает utime(TCHAR_TO_UTF8(*NormalizeFilename(Filename)), &Times)
```

<a id="sym-1188151"></a>

## FApplePlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 649 · function

```
FDateTime FApplePlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 649–661

```
652 Объявляет — struct stat FileInfo;
653 Если (Stat(Filename, &FileInfo) == -1)
655   Возвращает FDateTime::MinValue()
659 Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_atime);
660 Возвращает MacEpoch + TimeSinceEpoch
```

<a id="sym-1188152"></a>

## FApplePlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 663 · function

```
FString FApplePlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 663–666

```
665 Возвращает Filename
```

<a id="sym-1188153"></a>

## FApplePlatformFile::IsSymlink

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 668 · function

```
ESymlinkResult FApplePlatformFile::IsSymlink(const TCHAR * Filename)
```

AST · строки 668–676

```
670 Объявляет — struct stat FileInfo;
671 Если (Stat(Filename, &FileInfo) != -1 && S_ISLNK(FileInfo.st_mode))
673   Возвращает ESymlinkResult::Symlink
675 Возвращает ESymlinkResult::NonSymlink
```

<a id="sym-1188154"></a>

## FApplePlatformFile::OpenRead

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 678 · function

```
IFileHandle * FApplePlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 678–681

```
680 Возвращает GFileRegistry.InitialOpenFile(*NormalizeFilename(Filename))
```

<a id="sym-1188155"></a>

## FApplePlatformFile::OpenWrite

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 683 · function

```
IFileHandle * FApplePlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 683–751

```
685 Объявляет — int Flags = O_CREAT | O_CLOEXEC;
687 Если (bAllowRead)
689   Обновляет Flags операцией |= с O_RDWR
691 Иначе
693   Обновляет Flags операцией |= с O_WRONLY
696 Объявляет — const FString NormalizedFilename = NormalizeFilename(Filename);
698 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(*NormalizedFilename)
699 Объявляет — int32 Handle = open(TCHAR_TO_UTF8(*NormalizedFilename), Flags, GetModeFlagsForOpenWrite());
701 Если (Handle != -1)
703   Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
704   Ветка препроцессора — #if PLATFORM_MAC && UE_EDITOR && !UE_BUILD_SHIPPING
706     Если (flock(Handle, LOCK_NB | LOCK_EX) != 0)
708       Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
709       Объявляет — int CloseResult = close(Handle);
710       Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
711         Если (CloseResult >= 0)
713           Вызывает TRACE_PLATFORMFILE_END_CLOSE(Handle)
715         Иначе
717           Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(Handle)
719         Ветка препроцессора — #else
720           Операция — (void)CloseResult
722       Возвращает nullptr
726     Если (bAllowRead)
728       Вызывает flock(Handle, LOCK_NB | LOCK_SH)
733   Если (!bAppend)
735     Вызывает ftruncate(Handle, 0)
738   Объявляет — FFileHandleApple* FileHandleApple = new FFileHandleApple(Handle, *NormalizeDirectory(Filename), false);
740   Если (bAppend)
742     Вызывает FileHandleApple->SeekFromEnd(0)
744   Возвращает FileHandleApple
746 Иначе
748   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(*NormalizedFilename)
749   Возвращает nullptr
```

<a id="sym-1188156"></a>

## FApplePlatformFile::OpenMappedEx

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 753 · function

```
FOpenMappedResult FApplePlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

AST · строки 753–763

```
755 Объявляет — EOpenMappedFlags ActualOpenOptions = EOpenMappedFlags::None;
756 Если (EnumHasAnyFlags(OpenOptions, EOpenReadFlags::AllowWrite))
758   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenForWrite
759   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenExisting
762 Возвращает OpenMappedEx2(Filename, ActualOpenOptions, MaximumSize)
```

<a id="sym-1188157"></a>

## FApplePlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 765 · function

```
FOpenMappedResult FApplePlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

AST · строки 765–832

```
767 Объявляет — const FString NormalizedFilename = NormalizeFilename(Filename);
769 Объявляет — FString FinalPath;
770 Объявляет — const int32 Handle = OpenFileForMemMap(NormalizedFilename, OpenOptions, FinalPath);
771 Если (Handle == -1)
773   Возвращает MakeError(FString::Printf(TEXT("FApplePlatformFile::OpenMappedEx failed to open file '%s' in '%s' mode"), *NormalizedFilename, EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite) ? TEXT("write") : TEXT("read")))
776 Объявляет — struct stat FileInfo;
777 Записывает в FileInfo.st_size значение -1
778 Объявляет — const int StatResult = fstat(Handle, &FileInfo);
779 Если (StatResult == -1)
781   Вызывает close(Handle)
782   Возвращает MakeError(FString::Printf(TEXT("FApplePlatformFile::OpenMappedEx failed to get file info for file '%s'"), *NormalizedFilename))
785 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
787   Если (MaximumSize < 1)
789     Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
791       Если (FileInfo.st_size < 1)
793         Вызывает close(Handle)
794         Возвращает MakeError(TEXT("File size is 0"))
797       Записывает в MaximumSize значение FileInfo.st_size
799     Иначе
801       Вызывает close(Handle)
802       Возвращает MakeError(TEXT("No maximum size provided."))
805   Иначе
805     Если (MaximumSize > FileInfo.st_size)
807       Объявляет — int TruncResult = 0;
808       Тело цикла — do
808         Записывает в TruncResult значение ftruncate(Handle, MaximumSize)
808       Условие продолжения — (TruncResult < 0 && errno == EINTR)
810       Если (TruncResult == -1)
812         Вызывает close(Handle)
813         Возвращает MakeError(FString::Printf(TEXT("FApplePlatformFile::OpenMappedEx ftruncate failed to extend file '%s'"), *NormalizedFilename))
817 Иначе
819   Если (FileInfo.st_size < 1)
821     Вызывает close(Handle)
822     Возвращает MakeError(TEXT("File size is 0"))
825   Если (MaximumSize < 1 || MaximumSize > FileInfo.st_size)
827     Записывает в MaximumSize значение FileInfo.st_size
831 Возвращает MakeValue(new FMappedFileHandle(Handle, MaximumSize, FinalPath))
```

<a id="sym-1188158"></a>

## FApplePlatformFile::OpenFileForMemMap

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 834 · function

```
int32 FApplePlatformFile::OpenFileForMemMap(const FString & NormalizedFilename,EOpenMappedFlags OpenOptions,FString & OutFinalPath)
```

AST · строки 834–861

```
836 Записывает в OutFinalPath значение NormalizedFilename
838 Объявляет — int Flags = O_RDONLY | O_CLOEXEC;
839 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
841   Записывает в Flags значение O_RDWR | O_CLOEXEC
842   Если (!EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
844     Обновляет Flags операцией |= с O_CREAT
845     Обновляет Flags операцией |= с O_TRUNC
849 Объявляет — int32 Handle = -1;
851 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
853   Записывает в Handle значение open(TCHAR_TO_UTF8(*NormalizedFilename), Flags, GetModeFlagsForOpenWrite())
855 Иначе
857   Записывает в Handle значение open(TCHAR_TO_UTF8(*NormalizedFilename), Flags)
860 Возвращает Handle
```

<a id="sym-1188159"></a>

## FApplePlatformFile::DirectoryExists

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 863 · function

```
bool FApplePlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 863–871

```
865 Объявляет — struct stat FileInfo;
866 Если (Stat(Directory, &FileInfo) != -1)
868   Возвращает S_ISDIR(FileInfo.st_mode)
870 Возвращает false
```

<a id="sym-1188160"></a>

## FApplePlatformFile::CreateDirectory

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 873 · function

```
bool FApplePlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST с фрагментами · строки 873–888

```
875 Операция — SCOPED_AUTORELEASE_POOL
878 Ветка препроцессора — #if IS_PROGRAM
879   Если (mkdir(TCHAR_TO_UTF8(*NormalizeFilename(Directory)), 0775) == 0)
880     Возвращает true
881   Возвращает errno == EEXIST
882   Ветка препроцессора — #else
883     Объявляет — CFStringRef CFDirectory = FPlatformString::TCHARToCFString(*NormalizeFilename(Directory));
884     Объявляет — bool Result = [[NSFileManager defaultManager] createDirectoryAtPath:(NSString*)CFDirectory withIntermediateDirectories:true attributes:nil error:nil];
885     Вызывает CFRelease(CFDirectory)
886     Возвращает Result
```

<a id="sym-1188161"></a>

## FApplePlatformFile::DeleteDirectory

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 890 · function

```
bool FApplePlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 890–893

```
892 Возвращает rmdir(TCHAR_TO_UTF8(*NormalizeFilename(Directory))) == 0
```

<a id="sym-1188162"></a>

## FApplePlatformFile::GetStatData

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 895 · function

```
FFileStatData FApplePlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 895–904

```
897 Объявляет — struct stat FileInfo;
898 Если (Stat(FilenameOrDirectory, &FileInfo) != -1)
900   Возвращает MacStatToUEFileData(FileInfo)
903 Возвращает FFileStatData()
```

<a id="sym-1188163"></a>

## FApplePlatformFile::IterateDirectory

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 906 · function

```
bool FApplePlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST с фрагментами · строки 906–931

```
908 Объявляет — const FString DirectoryStr = Directory;
909 Объявляет — const FString NormalizedDirectoryStr = NormalizeFilename(Directory);
911 Возвращает IterateDirectoryCommon(Directory, [&Visitor, &DirectoryStr, &NormalizedDirectoryStr](struct dirent* InEntry) -> bool { SCOPED_AUTORELEASE_POOL; // Normalize any unicode forms so we match correctly const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding])); // Figure out whether it's a directory. Some protocols (like NFS) do not voluntarily return this as part of the directory entry, and need to be queried manually. bool bIsDirectory = (InEntry->d_type == DT_DIR); if (InEntry->d_type == DT_UNKNOWN || InEntry->d_type == DT_LNK) { struct stat StatInfo; if (stat(TCHAR_TO_UTF8(*(NormalizedDirectoryStr / NormalizedFilename)), &StatInfo) == 0) { bIsDirectory = S_ISDIR(StatInfo.st_mode); } } return Visitor.CallShouldVisitAndVisit(*(DirectoryStr / NormalizedFilename), bIsDirectory); })
```

<a id="sym-1188164"></a>

## FApplePlatformFile::IterateDirectory::__anoncb7c5dc30302

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 912 · function

```
bool FApplePlatformFile::IterateDirectory::__anoncb7c5dc30302(struct dirent* InEntry)
```

Лямбда AST с фрагментами · строки 912–930

```
911 Захват лямбды — [&Visitor, &DirectoryStr, &NormalizedDirectoryStr]
913 Операция — SCOPED_AUTORELEASE_POOL
916 Объявляет — const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding]));
919 Объявляет — bool bIsDirectory = (InEntry->d_type == DT_DIR);
920 Если (InEntry->d_type == DT_UNKNOWN || InEntry->d_type == DT_LNK)
922   Объявляет — struct stat StatInfo;
923   Если (stat(TCHAR_TO_UTF8(*(NormalizedDirectoryStr / NormalizedFilename)), &StatInfo) == 0)
925     Записывает в bIsDirectory значение S_ISDIR(StatInfo.st_mode)
929 Возвращает Visitor.CallShouldVisitAndVisit(*(DirectoryStr / NormalizedFilename), bIsDirectory)
```

<a id="sym-1188165"></a>

## FApplePlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 933 · function

```
bool FApplePlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST с фрагментами · строки 933–953

```
935 Объявляет — const FString DirectoryStr = Directory;
936 Объявляет — const FString NormalizedDirectoryStr = NormalizeFilename(Directory);
938 Возвращает IterateDirectoryCommon(Directory, [&Visitor, &DirectoryStr, &NormalizedDirectoryStr](struct dirent* InEntry) -> bool { SCOPED_AUTORELEASE_POOL; // Normalize any unicode forms so we match correctly const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding])); struct stat StatInfo; if (stat(TCHAR_TO_UTF8(*(NormalizedDirectoryStr / NormalizedFilename)), &StatInfo) == 0) { return Visitor.CallShouldVisitAndVisit(*(DirectoryStr / NormalizedFilename), MacStatToUEFileData(StatInfo)); } return true; })
```

<a id="sym-1188166"></a>

## FApplePlatformFile::IterateDirectoryStat::__anoncb7c5dc30402

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 939 · function

```
bool FApplePlatformFile::IterateDirectoryStat::__anoncb7c5dc30402(struct dirent* InEntry)
```

Лямбда AST с фрагментами · строки 939–952

```
938 Захват лямбды — [&Visitor, &DirectoryStr, &NormalizedDirectoryStr]
940 Операция — SCOPED_AUTORELEASE_POOL
943 Объявляет — const FString NormalizedFilename = UTF8_TO_TCHAR(([[[NSString stringWithUTF8String:InEntry->d_name] precomposedStringWithCanonicalMapping] cStringUsingEncoding:NSUTF8StringEncoding]));
945 Объявляет — struct stat StatInfo;
946 Если (stat(TCHAR_TO_UTF8(*(NormalizedDirectoryStr / NormalizedFilename)), &StatInfo) == 0)
948   Возвращает Visitor.CallShouldVisitAndVisit(*(DirectoryStr / NormalizedFilename), MacStatToUEFileData(StatInfo))
951 Возвращает true
```

<a id="sym-1188167"></a>

## FApplePlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 955 · function

```
bool FApplePlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (struct dirent *)> & Visitor)
```

AST · строки 955–973

```
957 Объявляет — bool Result = false;
958 Объявляет — DIR* Handle = opendir(Directory[0] ? TCHAR_TO_UTF8(Directory) : ".");
959 Если (Handle)
961   Записывает в Result значение true
962   Объявляет — struct dirent *Entry;
963   Цикл с условием — while (Result && (Entry = readdir(Handle)) != NULL)
965     Если (FCStringAnsi::Strcmp(Entry->d_name, ".") && FCStringAnsi::Strcmp(Entry->d_name, "..") && FCStringAnsi::Strcmp(Entry->d_name, ".DS_Store"))
967       Записывает в Result значение Visitor(Entry)
970   Вызывает closedir(Handle)
972 Возвращает Result
```

<a id="sym-1188168"></a>

## FApplePlatformFile::CopyFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 975 · function

```
bool FApplePlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 975–988

```
977 Объявляет — bool Result = IPlatformFile::CopyFile(To, From, ReadFlags, WriteFlags);
978 Если (Result)
980   Объявляет — struct stat FileInfo;
981   Если (Stat(From, &FileInfo) == 0)
983     Обновляет FileInfo.st_mode операцией |= с S_IWUSR
984     Вызывает chmod(TCHAR_TO_UTF8(*NormalizeFilename(To)), FileInfo.st_mode)
987 Возвращает Result
```

<a id="sym-1188169"></a>

## FApplePlatformFile::Stat

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 990 · function

```
int32 FApplePlatformFile::Stat(const TCHAR * Filename,struct stat * OutFileInfo)
```

AST · строки 990–993

```
992 Возвращает stat(TCHAR_TO_UTF8(*NormalizeFilename(Filename)), OutFileInfo)
```

<a id="sym-1188170"></a>

## FApplePlatformFile::GetModeFlagsForOpenWrite

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 995 · function

```
int FApplePlatformFile::GetModeFlagsForOpenWrite() const
```

AST · строки 995–998

```
997 Возвращает S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP | S_IROTH | S_IWOTH
```

<a id="sym-1188171"></a>

## AppleOpenCommon

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 1000 · function

```
int32 AppleOpenCommon(const TCHAR * Filename)
```

AST · строки 1000–1035

```
1002 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1003 Объявляет — int32 Handle = open(TCHAR_TO_UTF8(Filename), O_RDONLY | O_CLOEXEC);
1004 Если (Handle != -1)
1006   Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1007   Ветка препроцессора — #if PLATFORM_MAC && UE_EDITOR && !UE_BUILD_SHIPPING
1009     Если (flock(Handle, LOCK_NB | LOCK_SH) != 0)
1011       Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
1012       Объявляет — int CloseResult = close(Handle);
1013       Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1014         Если (CloseResult >= 0)
1016           Вызывает TRACE_PLATFORMFILE_END_CLOSE(Handle)
1018         Иначе
1020           Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(Handle)
1022         Ветка препроцессора — #else
1023           Операция — (void)CloseResult
1025       Возвращает -1
1028   Возвращает Handle
1030 Иначе
1032   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1033   Возвращает -1
```

<a id="sym-1188172"></a>

## AppleCloseCommon

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 1037 · function

```
void AppleCloseCommon(int32 FileHandle)
```

AST · строки 1037–1052

```
1039 Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(FileHandle)
1040 Вызывает flock(FileHandle, LOCK_UN | LOCK_NB)
1041 Объявляет — int CloseResult = close(FileHandle);
1042 Если (CloseResult >= 0)
1044   Вызывает TRACE_PLATFORMFILE_END_CLOSE(FileHandle)
1046 Иначе
1048   Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(FileHandle)
1049   Вызывает UE_LOGF(LogInit, Warning, "Failed to properly close file with errno: %d: %ls", errno, UTF8_TO_TCHAR(strerror(errno)))
```

<a id="sym-1188173"></a>

## FAppleFileRegistry::PlatformInitialOpenFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 1054 · function

```
FRegisteredFileHandle * FAppleFileRegistry::PlatformInitialOpenFile(const TCHAR * Filename)
```

AST · строки 1054–1065

```
1056 Объявляет — const int32 Handle = AppleOpenCommon(Filename);
1057 Если (Handle != -1)
1059   Возвращает new FFileHandleApple(Handle, Filename, true)
1059   Операция — ;
1061 Иначе
1063   Возвращает nullptr
```

<a id="sym-1188174"></a>

## FAppleFileRegistry::PlatformReopenFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 1067 · function

```
bool FAppleFileRegistry::PlatformReopenFile(FRegisteredFileHandle * Handle)
```

AST · строки 1067–1088

```
1069 Объявляет — FFileHandleApple* AppleHandle = static_cast<FFileHandleApple*>(Handle);
1071 Объявляет — bool bSuccess = true;
1072 Записывает в AppleHandle->FileHandle значение AppleOpenCommon(*(AppleHandle->Filename))
1073 Если (AppleHandle->FileHandle != -1)
1075   Если (lseek(AppleHandle->FileHandle, AppleHandle->FileOffset, SEEK_SET) == -1)
1077     Вызывает UE_LOGF(LogApplePlatformFile, Warning, "Could not seek to the previous position on handle for file '%ls'", *(AppleHandle->Filename))
1078     Записывает в bSuccess значение false
1081 Иначе
1083   Вызывает UE_LOGF(LogApplePlatformFile, Warning, "Could not reopen handle for file '%ls'", *(AppleHandle->Filename))
1084   Записывает в bSuccess значение false
1087 Возвращает bSuccess
```

<a id="sym-1188175"></a>

## FAppleFileRegistry::PlatformCloseFile

Source/Runtime/Core/Private/Apple/ApplePlatformFile.cpp, строка 1090 · function

```
void FAppleFileRegistry::PlatformCloseFile(FRegisteredFileHandle * Handle)
```

AST · строки 1090–1094

```
1092 Объявляет — FFileHandleApple* AppleHandle = static_cast<FFileHandleApple*>(Handle);
1093 Вызывает AppleCloseCommon(AppleHandle->FileHandle)
```

<a id="sym-1188176"></a>

## proc_pid_rusage

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 55 · prototype

```
int proc_pid_rusage(int pid,int flavor,rusage_info_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188177"></a>

## MmapWithTag

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 73 · function

```
void * MmapWithTag(void * __nullable Addr,const size_t Len,const int Prot,const int Flags,const MmapTag Tag,const off_t Offset)
```

AST · строки 73–77

```
76 Возвращает mmap(Addr, Len, Prot, Flags, (int32)Tag, Offset)
```

<a id="sym-1188178"></a>

## FApplePlatformAllocatorAllocate

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 79 · function

```
void * FApplePlatformAllocatorAllocate(CFIndex AllocSize,CFOptionFlags Hint,void * Info)
```

AST · строки 79–83

```
81 Объявляет — void* Mem = FMemory::Malloc(AllocSize, 16);
82 Возвращает Mem
```

<a id="sym-1188179"></a>

## FApplePlatformAllocatorReallocate

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 85 · function

```
void * FApplePlatformAllocatorReallocate(void * Ptr,CFIndex Newsize,CFOptionFlags Hint,void * Info)
```

AST · строки 85–89

```
87 Объявляет — void* Mem = FMemory::Realloc(Ptr, Newsize, 16);
88 Возвращает Mem
```

<a id="sym-1188180"></a>

## FApplePlatformAllocatorDeallocate

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 91 · function

```
void FApplePlatformAllocatorDeallocate(void * Ptr,void * Info)
```

Возвращает результат FMemory::Free с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FMemory::Free(Ptr)
```

<a id="sym-1188181"></a>

## FApplePlatformAllocatorPreferredSize

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 96 · function

```
CFIndex FApplePlatformAllocatorPreferredSize(CFIndex Size,CFOptionFlags Hint,void * Info)
```

Возвращает результат FMemory::QuantizeSize с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FMemory::QuantizeSize(Size)
```

<a id="sym-1188182"></a>

## FApplePlatformMemory::ConfigureDefaultCFAllocator

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 101 · function

```
void FApplePlatformMemory::ConfigureDefaultCFAllocator(void)
```

AST · строки 101–117

```
104 Объявляет — CFAllocatorContext AllocatorContext;
105 Записывает в AllocatorContext.version значение 0
106 Записывает в AllocatorContext.info значение nullptr
107 Записывает в AllocatorContext.retain значение nullptr
108 Записывает в AllocatorContext.release значение nullptr
109 Записывает в AllocatorContext.copyDescription значение nullptr
110 Записывает в AllocatorContext.allocate значение &FApplePlatformAllocatorAllocate
111 Записывает в AllocatorContext.reallocate значение &FApplePlatformAllocatorReallocate
112 Записывает в AllocatorContext.deallocate значение &FApplePlatformAllocatorDeallocate
113 Записывает в AllocatorContext.preferredSize значение &FApplePlatformAllocatorPreferredSize
115 Объявляет — CFAllocatorRef Alloc = CFAllocatorCreate(kCFAllocatorDefault, &AllocatorContext);
116 Вызывает CFAllocatorSetDefault(Alloc)
```

<a id="sym-1188183"></a>

## FApplePlatformMemory::NanoMallocInit

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 122 · function

```
void FApplePlatformMemory::NanoMallocInit()
```

AST · строки 122–190

```
141 Записывает в NanoRegionStart значение 0
142 Записывает в NanoRegionEnd значение 0
144 Объявляет — size_t MallocSize = 16;
145 Цикл с условием — while(true)
147   Объявляет — void* NanoMalloc = ::malloc(MallocSize);
148   Вызывает FMemory::Memzero(NanoMalloc, MallocSize)
150   Объявляет — kern_return_t kr = KERN_SUCCESS;
151   Объявляет — vm_address_t address = (vm_address_t)(NanoMalloc);
152   Объявляет — vm_size_t regionSizeInBytes = 0;
153   Объявляет — mach_port_t regionObjectOut;
154   Объявляет — vm_region_extended_info_data_t regionInfo;
155   Объявляет — mach_msg_type_number_t infoSize = VM_REGION_EXTENDED_INFO_COUNT;
156   Записывает в kr значение vm_region_64(mach_task_self(), &address, &regionSizeInBytes, VM_REGION_EXTENDED_INFO, (vm_region_info_t) &regionInfo, &infoSize, &regionObjectOut)
157   Вызывает check(kr == KERN_SUCCESS)
159   Вызывает ::free(NanoMalloc)
161   Если (regionInfo.user_tag == VM_MEMORY_MALLOC_NANO)
163     Объявляет — uint8_t* Start = (uint8_t*) address;
164     Объявляет — uint8_t* End = Start + regionSizeInBytes;
165     Записывает в NanoRegionStart значение address
166     Записывает в NanoRegionEnd значение (vm_address_t) End
167     Выходит из ближайшего цикла или switch — break;
170   Обновляет MallocSize операцией += с 16
172   Если (MallocSize > 256)
177     Вызывает check(NanoRegionStart == 0 && NanoRegionEnd == 0)
178     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1188184"></a>

## FApplePlatformMemory::Init

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 192 · function

```
void FApplePlatformMemory::Init()
```

AST · строки 192–223

```
196 Объявляет — static bool bInitDone = false;
197 Если (bInitDone)
198   Завершает вызов без значения
199 Записывает в bInitDone значение true
202 Вызывает FGenericPlatformMemory::Init()
204 Вызывает LLM(AppleLLM::Initialise())
206 Ветка препроцессора — #if PLATFORM_MAC
213   Вызывает LLM(FLowLevelMemTracker::Get().SetProgramSize(0))
216 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
217 Вызывает UE_LOGF(LogInit, Log, "Memory total: Physical=%.1fGB (%dGB approx) Pagefile=%.1fGB Virtual=%.1fGB", float(static_cast<double>(MemoryConstants.TotalPhysical)/1024.0/1024.0/1024.0), MemoryConstants.TotalPhysicalGB, float(static_cast<double>(MemoryConstants.TotalVirtual-MemoryConstants.TotalPhysical)/1024.0/1024.0/1024.0), float(static_cast<double>(MemoryConstants.TotalVirtual)/1024.0/1024.0/1024.0) )
```

<a id="sym-1188185"></a>

## SelectAllocatorToUse

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 229 · function

```
void SelectAllocatorToUse(const FPlatformMemoryStats & MemStats)
```

AST с фрагментами · строки 229–275

```
232 Если (getenv("UE4_FORCE_MALLOC_ANSI") != nullptr)
234   Вызывает NSLog(@"UE4_FORCE_MALLOC_ANSI is set, using Ansi allocator.\n")
235   Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Ansi
236   Завершает вызов без значения
238 Если (FORCE_ANSI_ALLOCATOR)
240   Вызывает NSLog(@"FORCE_ANSI_ALLOCATOR defined, using Ansi allocator.\n")
241   Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Ansi
242   Завершает вызов без значения
244 Если (!ENABLE_PGO_PROFILE && UE_APPLE_USE_MIMALLOC_MIN_FREE_RAM_MB && ((MemStats.AvailablePhysical / 1024 / 1024) >= UE_APPLE_USE_MIMALLOC_MIN_FREE_RAM_MB))
246   Вызывает NSLog(@"Using mimalloc allocator.\n")
247   Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Mimalloc
248   Завершает вызов без значения
250 Если (USE_MALLOC_BINNED3)
252   Если (!FApplePlatformMemory::CanOverallocateVirtualMemory())
254     Вызывает NSLog(@"MallocBinned3 requested but com.apple.developer.kernel.extended-virtual-addressing entitlement not found. Check your entitlements. Falling back to Ansi.\n")
255     Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Ansi
256     Завершает вызов без значения
259   Вызывает NSLog(@"Using MallocBinned3 allocator.\n")
260   Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Binned3
261   Завершает вызов без значения
263 Иначе
263   Если (USE_MALLOC_BINNED2)
265     Вызывает NSLog(@"Using MallocBinned2 allocator.\n")
266     Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Binned2
267     Завершает вызов без значения
269   Иначе
271     Вызывает NSLog(@"Defaulting to Ansi allocator.\n")
272     Записывает в FPlatformMemory::AllocatorToUse значение FPlatformMemory::EMemoryAllocatorToUse::Ansi
273     Завершает вызов без значения
```

<a id="sym-1188186"></a>

## FAppleMallocRouter::Realloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 286 · function

```
void * FAppleMallocRouter::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 286–294

```
288 Если (Ptr && FPlatformMemory::PtrIsOSMalloc(Ptr))
290   Возвращает ::realloc(Ptr, NewSize)
293 Возвращает T::Realloc(Ptr, NewSize, Alignment)
```

<a id="sym-1188187"></a>

## FAppleMallocRouter::TryRealloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 296 · function

```
void * FAppleMallocRouter::TryRealloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 296–304

```
298 Если (Ptr && FPlatformMemory::PtrIsOSMalloc(Ptr))
300   Возвращает ::realloc(Ptr, NewSize)
303 Возвращает T::TryRealloc(Ptr, NewSize, Alignment)
```

<a id="sym-1188188"></a>

## FAppleMallocRouter::Free

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 306 · function

```
void FAppleMallocRouter::Free(void * Ptr)
```

AST · строки 306–316

```
308 Если (Ptr && FPlatformMemory::PtrIsOSMalloc(Ptr))
310   Вызывает ::free(Ptr)
312 Иначе
314   Вызывает T::Free(Ptr)
```

<a id="sym-1188189"></a>

## FApplePlatformMemory::BaseAllocator

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 320 · function

```
FMalloc * FApplePlatformMemory::BaseAllocator()
```

AST · строки 320–379

```
322 Объявляет — static FMalloc* Instance = nullptr;
323 Если (Instance != nullptr)
325   Возвращает Instance
328 Объявляет — const FPlatformMemoryStats MemStats = FApplePlatformMemory::GetStats();
329 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
330   Вызывает FLowLevelMemTracker::Get().SetProgramSize(MemStats.UsedPhysical)
332 Записывает в FPlatformMemory::ProgramSize значение MemStats.UsedPhysical
334 Вызывает SelectAllocatorToUse(MemStats)
336 Выбор ветви — switch (AllocatorToUse)
338   Ветка EMemoryAllocatorToUse::Ansi
340     Записывает в Instance значение new FMallocAnsi()
341     Выходит из ближайшего цикла или switch — break;
344   Ветка EMemoryAllocatorToUse::Mimalloc
346     Записывает в Instance значение new FAppleMallocRouter<FMallocMimalloc>()
347     Выходит из ближайшего цикла или switch — break;
350   Ветка EMemoryAllocatorToUse::Binned3
352     Записывает в Instance значение new FAppleMallocRouter<FMallocBinned3>()
353     Выходит из ближайшего цикла или switch — break;
356   Ветка EMemoryAllocatorToUse::Binned2
358     Записывает в Instance значение new FAppleMallocRouter<FMallocBinned2>()
359     Выходит из ближайшего цикла или switch — break;
362   Ветка default
363   Ветка EMemoryAllocatorToUse::Binned
366     Объявляет — vm_statistics64 Stats{};
367     Объявляет — mach_msg_type_number_t StatsSize = HOST_VM_INFO64_COUNT;
368     Вызывает host_statistics64(mach_host_self(), HOST_VM_INFO64, (host_info_t)&Stats, &StatsSize)
372     Объявляет — uint64 MemoryLimit = FMath::Min<uint64>( uint64(1) << FMath::CeilLogTwo((Stats.free_count + Stats.inactive_count) * GetConstants().PageSize), 0x100000000);
375     Записывает в Instance значение new FMallocBinned((uint32)(GetConstants().PageSize&MAX_uint32), MemoryLimit)
378 Возвращает Instance
```

<a id="sym-1188190"></a>

## FApplePlatformMemory::GetStats

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 381 · function

```
FPlatformMemoryStats FApplePlatformMemory::GetStats()
```

AST с фрагментами · строки 381–437

```
383 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
384 Объявляет — static FPlatformMemoryStats MemoryStats;
387 Объявляет — vm_statistics64 Stats{};
388 Объявляет — task_vm_info ProcessStats{};
389 Объявляет — mach_msg_type_number_t StatsSize = HOST_VM_INFO64_COUNT;
390 Объявляет — mach_msg_type_number_t ProcessStatsSize = TASK_VM_INFO_COUNT;
391 Вызывает FMemory::Memset(&Stats, 0, sizeof(Stats))
392 Если (host_statistics64(mach_host_self(), HOST_VM_INFO64, (host_info_t)&Stats, &StatsSize))
394   Вызывает UE_LOGF(LogTemp, Warning, "Failed to fetch vm statistics")
396 Если (task_info(mach_task_self(), TASK_VM_INFO, (task_info_t)&ProcessStats, &ProcessStatsSize))
398   Вызывает UE_LOGF(LogTemp, Warning, "Failed to fetch task-level vm statistics")
401 Объявляет — uint64_t FreeMem = 0;
402 Ветка препроцессора — #if PLATFORM_IOS
403   Записывает в FreeMem значение os_proc_available_memory()
404   Ветка препроцессора — #else
405     Записывает в FreeMem значение (Stats.free_count + Stats.inactive_count) * MemoryConstants.PageSize
408 Записывает в MemoryStats.AvailablePhysical значение FreeMem
414 Записывает в MemoryStats.AvailableVirtual значение (Stats.free_count + Stats.inactive_count) * MemoryConstants.PageSize
416 Объявляет — struct rusage_info_v5 rusage_payload;
418 Объявляет — int ret = proc_pid_rusage(getpid(), RUSAGE_INFO_V5, // I.e., new RUSAGE_INFO_V5 as RUSAGE_INFO_V6 is unsupported on iOS 15. (rusage_info_t *)&rusage_payload);
421 Вызывает NSCAssert(ret == 0, @"Could not get rusage: %i.", errno)
423 Записывает в MemoryStats.UsedPhysical значение rusage_payload.ri_phys_footprint
425 Если (MemoryStats.UsedPhysical > MemoryStats.PeakUsedPhysical)
427   Записывает в MemoryStats.PeakUsedPhysical значение MemoryStats.UsedPhysical
430 Записывает в MemoryStats.UsedVirtual значение ProcessStats.virtual_size
431 Если (MemoryStats.UsedVirtual > MemoryStats.PeakUsedVirtual)
433   Записывает в MemoryStats.PeakUsedVirtual значение MemoryStats.UsedVirtual
436 Возвращает MemoryStats
```

<a id="sym-1188191"></a>

## FApplePlatformMemory::GetConstants

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 439 · function

```
const FPlatformMemoryConstants & FApplePlatformMemory::GetConstants()
```

Границы Ctags с фрагментами · строки 439–495

```
441 Объявляет — static FPlatformMemoryConstants MemoryConstants;
443 Если ( MemoryConstants.TotalPhysical == 0 )
446   Объявляет — int64 AvailablePhysical = 0;
448   Ветка препроцессора — #if PLATFORM_IOS && !WITH_IOS_SIMULATOR
449     Записывает в AvailablePhysical значение os_proc_available_memory()
450     Ветка препроцессора — #else
451       Объявляет — int Mib[] = {CTL_HW, HW_MEMSIZE};
452       Объявляет — size_t Length = sizeof(int64);
453       Вызывает sysctl(Mib, 2, &AvailablePhysical, &Length, NULL, 0)
456   Записывает в MemoryConstants.TotalPhysical значение AvailablePhysical
457   Записывает в MemoryConstants.TotalVirtual значение AvailablePhysical
458   Записывает в MemoryConstants.PageSize значение (uint32)vm_page_size
459   Записывает в MemoryConstants.OsAllocationGranularity значение (uint32)vm_page_size
460   Записывает в MemoryConstants.BinnedPageSize значение FMath::Max((SIZE_T)65536, (SIZE_T)vm_page_size)
465   Записывает в MemoryConstants.TotalPhysicalGB значение ([NSProcessInfo processInfo].physicalMemory + (1024*1024*1024 - 1)) / 1024 / 1024 / 1024
466   Записывает в MemoryConstants.AddressLimit значение FPlatformMath::RoundUpToPowerOfTwo64(MemoryConstants.TotalPhysical)
469   Объявляет — mach_port_t HostPort = mach_host_self();
470   Объявляет — mach_msg_type_number_t HostSize = sizeof(vm_statistics64_data_t) / sizeof(integer_t);
473   Объявляет — vm_size_t PageSize = 0;
474   Вызывает host_page_size(HostPort, &PageSize)
475   Вызывает ensure(vm_page_size == PageSize)
477   Объявляет — vm_statistics64_data_t vm_stat;
478   Если (host_statistics64(HostPort, HOST_VM_INFO64, (host_info_t)&vm_stat, &HostSize) != KERN_SUCCESS)
480     Вызывает UE_LOGF(LogTemp, Warning, "Failed to fetch vm statistics")
481     Возвращает MemoryConstants
484   Объявляет — uint64 VMemUsed = (vm_stat.active_count + vm_stat.inactive_count + vm_stat.wire_count) * PageSize;
488   Объявляет — uint64 VMemFree = vm_stat.free_count * PageSize;
489   Объявляет — uint64 VMemTotal = VMemUsed + VMemFree;
491   Записывает в MemoryConstants.TotalVirtual значение VMemTotal
494 Возвращает MemoryConstants
```

<a id="sym-1188192"></a>

## FApplePlatformMemory::GetMemoryUsedFast

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 497 · function

```
uint64 FApplePlatformMemory::GetMemoryUsedFast()
```

AST · строки 497–503

```
499 Объявляет — mach_task_basic_info_data_t TaskInfo;
500 Объявляет — mach_msg_type_number_t TaskInfoCount = MACH_TASK_BASIC_INFO_COUNT;
501 Вызывает task_info( mach_task_self(), MACH_TASK_BASIC_INFO, (task_info_t)&TaskInfo, &TaskInfoCount )
502 Возвращает TaskInfo.resident_size
```

<a id="sym-1188193"></a>

## FApplePlatformMemory::PageProtect

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 505 · function

```
bool FApplePlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

AST · строки 505–525

```
507 Объявляет — int32 ProtectMode;
508 Если (bCanRead && bCanWrite)
510   Записывает в ProtectMode значение PROT_READ | PROT_WRITE
512 Иначе
512   Если (bCanRead)
514     Записывает в ProtectMode значение PROT_READ
516   Иначе
516     Если (bCanWrite)
518       Записывает в ProtectMode значение PROT_WRITE
520     Иначе
522       Записывает в ProtectMode значение PROT_NONE
524 Возвращает mprotect(Ptr, Size, static_cast<int32>(ProtectMode)) == 0
```

<a id="sym-1188194"></a>

## FApplePlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 555 · function

```
void * _Nullable FApplePlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

AST · строки 555–649

```
558 Ветка препроцессора — #if USE_MALLOC_BINNED2
559   Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
561   Объявляет — SIZE_T SizeInWholePages = (Size % OSPageSize) ? (Size + OSPageSize - (Size % OSPageSize)) : Size;
562   Объявляет — void* Pointer = nullptr;
565   Объявляет — const SIZE_T ExpectedAlignment = FPlatformMemory::GetConstants().BinnedPageSize;
567   Ветка препроцессора — #if UE_PLATFORM_SANITY_CHECK_OS_ALLOCATIONS
568     Объявляет — const SIZE_T DescriptorSize = OSPageSize;
569     Ветка препроцессора — #else
570       Объявляет — const SIZE_T DescriptorSize = 0;
573   Объявляет — SIZE_T ActualSizeMapped = SizeInWholePages + ExpectedAlignment;
577   Объявляет — void* PointerWeGotFromMMap = MmapWithTag(nullptr, ActualSizeMapped, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, MmapTag::BinnedAllocFromOS, 0);
580   Записывает в Pointer значение PointerWeGotFromMMap
581   Если (Pointer == MAP_FAILED)
583     Вызывает FPlatformMemory::OnOutOfMemory(ActualSizeMapped, ExpectedAlignment)
587   Объявляет — SIZE_T Offset = (reinterpret_cast<SIZE_T>(Pointer) % ExpectedAlignment);
590   Если (LIKELY(Offset != 0))
593     Объявляет — SIZE_T SizeToNextAlignedPointer = ExpectedAlignment - Offset;
594     Объявляет — void* AlignedPointer = reinterpret_cast<void*>(reinterpret_cast<SIZE_T>(Pointer) + SizeToNextAlignedPointer);
597     Если (munmap(Pointer, SizeToNextAlignedPointer) != 0)
599       Вызывает FPlatformMemory::OnOutOfMemory(SizeToNextAlignedPointer, ExpectedAlignment)
604     Обновляет ActualSizeMapped операцией -= с SizeToNextAlignedPointer
607     Записывает в Pointer значение AlignedPointer
612   Вызывает checkf((reinterpret_cast<SIZE_T>(Pointer) % ExpectedAlignment) == 0, TEXT("BinnedAllocFromOS(): Internal error: did not align the pointer as expected."))
615   Объявляет — void* TailPtr = reinterpret_cast<void*>(reinterpret_cast<SIZE_T>(Pointer) + SizeInWholePages + DescriptorSize);
616   Объявляет — SSIZE_T TailSize = ActualSizeMapped - SizeInWholePages - DescriptorSize;
618   Если (LIKELY(TailSize > 0))
620     Если (munmap(TailPtr, TailSize) != 0)
622       Вызывает FPlatformMemory::OnOutOfMemory(TailSize, ExpectedAlignment)
628   Если (LIKELY(DescriptorSize > 0))
630     Объявляет — FOSAllocationDescriptor* AllocDescriptor = reinterpret_cast<FOSAllocationDescriptor*>(reinterpret_cast<SIZE_T>(Pointer) + Size);
631     Записывает в AllocDescriptor->Magic значение FOSAllocationDescriptor::MagicType::Marker
632     Записывает в AllocDescriptor->PointerToUnmap значение Pointer
633     Записывает в AllocDescriptor->SizeToUnmap значение SizeInWholePages + DescriptorSize
634     Записывает в AllocDescriptor->OriginalSizeAsPassed значение Size
637   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Pointer, Size))
638   Возвращает Pointer
639   Ветка препроцессора — #else
640     Объявляет — void* Ptr = MmapWithTag(nullptr, Size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, MmapTag::BinnedAllocFromOS, 0);
641     Если (Ptr == (void*)-1)
643       Вызывает UE_LOGF(LogTemp, Warning, "mmap failure allocating %zu, error code: %d", Size, errno)
644       Записывает в Ptr значение nullptr
646     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
647     Возвращает Ptr
```

<a id="sym-1188195"></a>

## FApplePlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 651 · function

```
void FApplePlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

AST · строки 651–716

```
654 Ветка препроцессора — #if USE_MALLOC_BINNED2
655   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
657   Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
658   Объявляет — SIZE_T SizeInWholePages = (Size % OSPageSize) ? (Size + OSPageSize - (Size % OSPageSize)) : Size;
660   Ветка препроцессора — #if (UE_PLATFORM_SANITY_CHECK_OS_ALLOCATIONS)
662     Объявляет — const SIZE_T DescriptorSize = OSPageSize;
664     Объявляет — FOSAllocationDescriptor* AllocDescriptor = reinterpret_cast<FOSAllocationDescriptor*>(reinterpret_cast<SIZE_T>(Ptr) + Size);
665     Если (UNLIKELY(AllocDescriptor->Magic != FOSAllocationDescriptor::MagicType::Marker))
667       Вызывает UE_LOGF(LogHAL, Fatal, "BinnedFreeToOS() has been passed an address %p (size %llu) not allocated through it.", Ptr, (uint64)Size)
669       Завершает вызов без значения
672     Объявляет — void* PointerToUnmap = AllocDescriptor->PointerToUnmap;
673     Объявляет — SIZE_T SizeToUnmap = AllocDescriptor->SizeToUnmap;
676     Если (UNLIKELY(PointerToUnmap != Ptr || SizeToUnmap != SizeInWholePages + DescriptorSize))
678       Вызывает UE_LOGF(LogHAL, Fatal, "BinnedFreeToOS(): info mismatch: descriptor ptr: %p, size %llu, but our pointer is %p and size %llu.", PointerToUnmap, SizeToUnmap, AllocDescriptor, (uint64)(SizeInWholePages + DescriptorSize))
680       Завершает вызов без значения
683     Если (UNLIKELY(AllocDescriptor->OriginalSizeAsPassed != Size))
685       Вызывает UE_LOGF(LogHAL, Fatal, "BinnedFreeToOS(): info mismatch: descriptor original size %llu, our size is %llu for pointer %p", AllocDescriptor->OriginalSizeAsPassed, Size, Ptr)
687       Завершает вызов без значения
690     Записывает в AllocDescriptor значение nullptr
692     Если (UNLIKELY(munmap(PointerToUnmap, SizeToUnmap) != 0))
694       Вызывает FPlatformMemory::OnOutOfMemory(SizeToUnmap, 0)
698     Ветка препроцессора — #else
700       Если (UNLIKELY(munmap(Ptr, SizeInWholePages) != 0))
702         Вызывает FPlatformMemory::OnOutOfMemory(SizeInWholePages, 0)
707   Ветка препроцессора — #else
708     Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
709     Если (munmap(Ptr, Size) != 0)
711       Объявляет — const int ErrNo = errno;
712       Вызывает UE_LOGF(LogHAL, Fatal, "munmap(addr=%p, len=%llu) failed with errno = %d (%ls)", Ptr, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
```

<a id="sym-1188196"></a>

## FApplePlatformMemory::PtrIsOSMalloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 718 · function

```
bool FApplePlatformMemory::PtrIsOSMalloc(void * Ptr)
```

AST · строки 718–721

```
720 Возвращает malloc_zone_from_ptr(Ptr) != nullptr
```

<a id="sym-1188197"></a>

## FApplePlatformMemory::IsNanoMallocAvailable

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 723 · function

```
bool FApplePlatformMemory::IsNanoMallocAvailable()
```

AST · строки 723–726

```
725 Возвращает (NanoRegionStart != 0) && (NanoRegionEnd != 0)
```

<a id="sym-1188198"></a>

## FApplePlatformMemory::PtrIsFromNanoMalloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 728 · function

```
bool FApplePlatformMemory::PtrIsFromNanoMalloc(void * Ptr)
```

AST · строки 728–731

```
730 Возвращает IsNanoMallocAvailable() && ((uintptr_t) Ptr >= NanoRegionStart && (uintptr_t) Ptr < NanoRegionEnd)
```

<a id="sym-1188199"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 733 · function

```
size_t FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

Границы Ctags · строки 733–737

```
735 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
736 Возвращает OSPageSize
```

<a id="sym-1188200"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 739 · function

```
size_t FApplePlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

Границы Ctags · строки 739–743

```
741 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
742 Возвращает OSPageSize
```

<a id="sym-1188201"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 745 · function

```
FApplePlatformMemory::FPlatformVirtualMemoryBlock FApplePlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t InSize,size_t InAlignment)
```

Границы Ctags · строки 745–760

```
747 Объявляет — FPlatformVirtualMemoryBlock Result;
748 Записывает в InSize значение Align(InSize, GetVirtualSizeAlignment())
749 Записывает в Result.VMSizeDivVirtualSizeAlignment значение InSize / GetVirtualSizeAlignment()
750 Объявляет — size_t Alignment = FMath::Max(InAlignment, GetVirtualSizeAlignment());
751 Вызывает check(Alignment <= GetVirtualSizeAlignment())
753 Записывает в Result.Ptr значение MmapWithTag(nullptr, Result.GetActualSize(), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, MmapTag::AllocateVirtualMemoryBlock, 0)
754 Если (!LIKELY(Result.Ptr != MAP_FAILED))
756   Вызывает FPlatformMemory::OnOutOfMemory(Result.GetActualSize(), InAlignment)
758 Вызывает check(Result.Ptr && IsAligned(Result.Ptr, Alignment))
759 Возвращает Result
```

<a id="sym-1188202"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 764 · function

```
void FApplePlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

Границы Ctags · строки 764–778

```
766 Если (Ptr)
768   Вызывает check(GetActualSize() > 0)
769   Если (munmap(Ptr, GetActualSize()) != 0)
772     Вызывает FPlatformMemory::OnOutOfMemory(GetActualSize(), 0)
775   Записывает в Ptr значение nullptr
776   Записывает в VMSizeDivVirtualSizeAlignment значение 0
```

<a id="sym-1188203"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 780 · function

```
void FApplePlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 780–785

```
782 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
783 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
784 Вызывает madvise(((uint8*)Ptr) + InOffset, InSize, MADV_FREE_REUSE)
```

<a id="sym-1188204"></a>

## FApplePlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 787 · function

```
void FApplePlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 787–796

```
789 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
790 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
791 Если (madvise(((uint8*)Ptr) + InOffset, InSize, MADV_FREE_REUSABLE) != 0)
794   Вызывает FPlatformMemory::OnOutOfMemory(InSize, 0)
```

<a id="sym-1188205"></a>

## LLMAlloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 810 · function

```
void * LLMAlloc(size_t Size)
```

AST · строки 810–825

```
812 Объявляет — void* Ptr = MmapWithTag(nullptr, Size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, MmapTag::LLMAlloc, 0);
813 Если (Ptr == MAP_FAILED)
815   Объявляет — const int ErrNo = errno;
816   Вызывает UE_LOGF(LogHAL, Error, "mmap(Size=%llu) failed with errno = %d (%ls)", Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
819 Иначе
821   Обновляет LLMMallocTotal операцией += с Size
824 Возвращает Ptr
```

<a id="sym-1188206"></a>

## LLMFree

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 827 · function

```
void LLMFree(void * Addr,size_t Size)
```

AST · строки 827–836

```
829 Обновляет LLMMallocTotal операцией -= с Size
830 Если (Addr != nullptr && munmap(Addr, Size) != 0)
832   Объявляет — const int ErrNo = errno;
833   Вызывает UE_LOGF(LogHAL, Fatal, "munmap(addr=%p, len=%llu) failed with errno = %d (%ls)", Addr, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
```

<a id="sym-1188207"></a>

## FApplePlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 840 · function

```
bool FApplePlatformMemory::GetLLMAllocFunctions(void * _Nonnull (* _Nonnull & OutAllocFunction)(size_t),void (* _Nonnull & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

AST · строки 840–850

```
842 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
843   Записывает в OutAllocFunction значение LLMAlloc
844   Записывает в OutFreeFunction значение LLMFree
845   Записывает в OutAlignment значение vm_page_size
846   Возвращает true
847   Ветка препроцессора — #else
848     Возвращает false
```

<a id="sym-1188208"></a>

## __CFRecordAllocationEvent

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 870 · prototype

```
void __CFRecordAllocationEvent(int32_t CFTraceType,void * Ptr,int64_t Size,uint64_t Data,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188209"></a>

## __CFSetLastAllocationEventName

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 871 · prototype

```
void __CFSetLastAllocationEventName(void * Ptr,const char * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188210"></a>

## FApplePlatformMemory::OnLowLevelMemory_Alloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 889 · function

```
void FApplePlatformMemory::OnLowLevelMemory_Alloc(void const * Pointer,uint64 Size,uint64 Tag)
```

Внешние ветви препроцессора по исходному тексту

```
#if APPLE_SUPPORT_INSTRUMENTED_ALLOCS
#if USE_APPLE_SUPPORT_INSTRUMENTED_ALLOCS
```

AST · строки 889–910

```
891 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
892   Объявляет — const char* EventName = FLowLevelMemTracker::IsEnabled() ? LLMGetTagNameANSI((ELLMTag)Tag) : "UE";
896   Если (Tag == (uint64)ELLMTracker::Platform)
898     Вызывает __CFSetLastAllocationEventName((void*)Pointer, EventName)
899     Завершает вызов без значения
901   Ветка препроцессора — #else
902     Объявляет — const char* EventName = "UE";
905 Если (malloc_logger)
907   Вызывает malloc_logger((uint32_t)MallocLogger::Alloc, 0, (uintptr_t)Size, 0, (uintptr_t)Pointer, 0)
908   Вызывает __CFSetLastAllocationEventName((void*)Pointer, EventName)
```

<a id="sym-1188211"></a>

## FApplePlatformMemory::OnLowLevelMemory_Free

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 912 · function

```
void FApplePlatformMemory::OnLowLevelMemory_Free(void const * Pointer,uint64 Size,uint64 Tag)
```

Внешние ветви препроцессора по исходному тексту

```
#if APPLE_SUPPORT_INSTRUMENTED_ALLOCS
#if USE_APPLE_SUPPORT_INSTRUMENTED_ALLOCS
```

AST · строки 912–926

```
914 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
916   Если (Tag == (uint64)ELLMTracker::Platform)
918     Завершает вызов без значения
922 Если (malloc_logger)
924   Вызывает malloc_logger((uint32_t)MallocLogger::Dealloc, 0, (uintptr_t)Pointer, 0, 0, 0)
```

<a id="sym-1188212"></a>

## FApplePlatformMemory::OnLowLevelMemory_Alloc

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 930 · function

```
void FApplePlatformMemory::OnLowLevelMemory_Alloc(void const * Pointer,uint64 Size,uint64 Tag)
```

Внешние ветви препроцессора по исходному тексту

```
#if APPLE_SUPPORT_INSTRUMENTED_ALLOCS
#if USE_APPLE_SUPPORT_INSTRUMENTED_ALLOCS → #else
```

AST · строки 930–932

```
931 Пустое тело функции.
```

<a id="sym-1188213"></a>

## FApplePlatformMemory::OnLowLevelMemory_Free

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 934 · function

```
void FApplePlatformMemory::OnLowLevelMemory_Free(void const * Pointer,uint64 Size,uint64 Tag)
```

Внешние ветви препроцессора по исходному тексту

```
#if APPLE_SUPPORT_INSTRUMENTED_ALLOCS
#if USE_APPLE_SUPPORT_INSTRUMENTED_ALLOCS → #else
```

AST · строки 934–936

```
935 Пустое тело функции.
```

<a id="sym-1188214"></a>

## FApplePlatformMemory::CanOverallocateVirtualMemory

Source/Runtime/Core/Private/Apple/ApplePlatformMemory.cpp, строка 942 · function

```
bool FApplePlatformMemory::CanOverallocateVirtualMemory()
```

AST · строки 942–950

```
944 Ветка препроцессора — #if PLATFORM_IOS || PLATFORM_TVOS
945   Объявляет — static bool bHasExtendedVirtualAddressingEntitlement = FIOSPlatformMisc::IsEntitlementEnabled("com.apple.developer.kernel.extended-virtual-addressing");
946   Возвращает bHasExtendedVirtualAddressingEntitlement
947   Ветка препроцессора — #else
948     Возвращает true
```

<a id="sym-1188215"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogApplePlatformMisc,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1188216"></a>

## FApplePlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 32 · function

```
bool FApplePlatformMisc::IsDebuggerPresent()
```

AST · строки 32–48

```
36 Если (GIgnoreDebugger)
38   Возвращает false
41 Объявляет — struct kinfo_proc Info;
42 Объявляет — int32 Mib[] = { CTL_KERN, KERN_PROC, KERN_PROC_PID, getpid() };
43 Объявляет — SIZE_T Size = sizeof(Info);
45 Вызывает sysctl(Mib, sizeof(Mib) / sizeof(*Mib), &Info, &Size, NULL, 0)
47 Возвращает (Info.kp_proc.p_flag & P_TRACED) != 0
```

<a id="sym-1188217"></a>

## FApplePlatformMisc::MemoryBarrier

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 52 · function

```
void FApplePlatformMisc::MemoryBarrier()
```

Передаёт управление __sync_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает __sync_synchronize()
```

<a id="sym-1188218"></a>

## FApplePlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 57 · function

```
FString FApplePlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

AST · строки 57–72

```
61 Объявляет — FString FixedVariableName = VariableName;
62 Вызывает FixedVariableName.ReplaceInline(TEXT("-"), TEXT("_"))
63 Объявляет — ANSICHAR *AnsiResult = getenv(TCHAR_TO_ANSI(*FixedVariableName));
64 Если (AnsiResult)
66   Возвращает ANSI_TO_TCHAR(AnsiResult)
68 Иначе
70   Возвращает FString()
```

<a id="sym-1188219"></a>

## FApplePlatformMisc::LocalPrint

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 74 · function

```
void FApplePlatformMisc::LocalPrint(const TCHAR * Message)
```

AST · строки 74–85

```
76 Ветка препроцессора — #if !UE_BUILD_SHIPPING || ENABLE_PGO_PROFILE
79   Вызывает os_log(OS_LOG_DEFAULT, "[UE] %{public}s", TCHAR_TO_UTF8(Message))
80   Ветка препроцессора — #else
83     Вызывает os_log(OS_LOG_DEFAULT, "[UE] %s", TCHAR_TO_UTF8(Message))
```

<a id="sym-1188220"></a>

## FApplePlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 87 · function

```
const TCHAR * FApplePlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

AST · строки 87–105

```
89 Вызывает check(OutBuffer && BufferCount)
90 Записывает в *OutBuffer значение TEXT('\0')
91 Если (Error == 0)
93   Записывает в Error значение errno
95 Объявляет — char* ErrorBuffer = (char*)alloca(BufferCount);
96 Если (strerror_r(Error, ErrorBuffer, 1024) == 0)
98   Вызывает FCString::Strncpy(OutBuffer, UTF8_TO_TCHAR((const ANSICHAR*)ErrorBuffer), BufferCount)
100 Иначе
102   Записывает в *OutBuffer значение TEXT('\0')
104 Возвращает OutBuffer
```

<a id="sym-1188221"></a>

## FApplePlatformMisc::GetLastError

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 107 · function

```
uint32 FApplePlatformMisc::GetLastError()
```

AST · строки 107–110

```
109 Возвращает (uint32)errno
```

<a id="sym-1188222"></a>

## FApplePlatformMisc::GetDefaultLocale

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 112 · function

```
FString FApplePlatformMisc::GetDefaultLocale()
```

AST с фрагментами · строки 112–122

```
114 Объявляет — CFLocaleRef Locale = CFLocaleCopyCurrent();
115 Объявляет — CFStringRef LangCodeStr = (CFStringRef)CFLocaleGetValue(Locale, kCFLocaleLanguageCode);
116 Объявляет — FString LangCode((__bridge NSString*)LangCodeStr);
117 Объявляет — CFStringRef CountryCodeStr = (CFStringRef)CFLocaleGetValue(Locale, kCFLocaleCountryCode);
118 Объявляет — FString CountryCode((__bridge NSString*)CountryCodeStr);
119 Вызывает CFRelease(Locale)
121 Возвращает CountryCode.IsEmpty() ? LangCode : FString::Printf(TEXT("%s-%s"), *LangCode, *CountryCode)
```

<a id="sym-1188223"></a>

## FApplePlatformMisc::GetDefaultLanguage

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 124 · function

```
FString FApplePlatformMisc::GetDefaultLanguage()
```

AST с фрагментами · строки 124–132

```
126 Объявляет — CFArrayRef Languages = CFLocaleCopyPreferredLanguages();
127 Объявляет — CFStringRef LangCodeStr = (CFStringRef)CFArrayGetValueAtIndex(Languages, 0);
128 Объявляет — FString LangCode((__bridge NSString*)LangCodeStr);
129 Вызывает CFRelease(Languages)
131 Возвращает LangCode
```

<a id="sym-1188224"></a>

## FApplePlatformMisc::NumberOfCores

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 134 · function

```
int32 FApplePlatformMisc::NumberOfCores()
```

AST · строки 134–147

```
137 Объявляет — static int32 NumberOfCores = -1;
138 Если (NumberOfCores == -1)
140   Объявляет — SIZE_T Size = sizeof(int32);
141   Если (sysctlbyname("hw.ncpu", &NumberOfCores, &Size, nullptr, 0) != 0)
143     Записывает в NumberOfCores значение 1
146 Возвращает NumberOfCores
```

<a id="sym-1188225"></a>

## FApplePlatformMisc::CreateGuid

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 149 · function

```
void FApplePlatformMisc::CreateGuid(FGuid & Result)
```

AST · строки 149–159

```
151 Объявляет — uuid_t UUID;
152 Вызывает uuid_generate(UUID)
154 Объявляет — uint32* Values = (uint32*)(&UUID[0]);
155 Записывает в Result[0] значение Values[0]
156 Записывает в Result[1] значение Values[1]
157 Записывает в Result[2] значение Values[2]
158 Записывает в Result[3] значение Values[3]
```

<a id="sym-1188226"></a>

## FApplePlatformMisc::CreateAutoreleasePool

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 161 · function

```
void * FApplePlatformMisc::CreateAutoreleasePool()
```

AST с фрагментами · строки 161–164

```
163 Возвращает [[NSAutoreleasePool alloc] init]
```

<a id="sym-1188227"></a>

## FApplePlatformMisc::ReleaseAutoreleasePool

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 166 · function

```
void FApplePlatformMisc::ReleaseAutoreleasePool(void * Pool)
```

AST с фрагментами · строки 166–169

```
168 Фрагмент с неоднозначным синтаксисом — [(NSAutoreleasePool*)Pool release]
168 Операция — ;
```

<a id="sym-1188228"></a>

## CalcTableCheckSum

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 189 · function

```
uint32 CalcTableCheckSum(const uint32 * Table,uint32 NumberOfBytesInTable)
```

AST · строки 189–198

```
191 Объявляет — uint32 Sum = 0;
192 Объявляет — uint32 NumLongs = (NumberOfBytesInTable + 3) / 4;
193 Цикл с условием — while (NumLongs-- > 0)
195   Обновляет Sum операцией += с CFSwapInt32HostToBig(*Table++)
197 Возвращает Sum
```

<a id="sym-1188229"></a>

## CalcTableDataRefCheckSum

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 200 · function

```
uint32 CalcTableDataRefCheckSum(CFDataRef DataRef)
```

AST · строки 200–205

```
202 Объявляет — const uint32 *DataBuff = (const uint32 *)CFDataGetBytePtr(DataRef);
203 Объявляет — uint32 DataLength = (uint32)CFDataGetLength(DataRef);
204 Возвращает CalcTableCheckSum(DataBuff, DataLength)
```

<a id="sym-1188230"></a>

## GetBytesForFont

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 212 · function

```
void GetBytesForFont(const NSString * InFontName,OUT TArray<uint8> & OutBytes)
```

AST · строки 212–310

```
214 Объявляет — CGFontRef cgFont = CGFontCreateWithFontName((CFStringRef)InFontName);
216 Если (cgFont)
218   Вызывает CFRetain(cgFont)
221   Объявляет — CFArrayRef Tags = CGFontCopyTableTags(cgFont);
222   Объявляет — int TableCount = CFArrayGetCount(Tags);
225   Объявляет — TArray<size_t> TableSizes;
227   Объявляет — bool bContainsCFFTable = false;
229   Объявляет — size_t TotalSize = sizeof(FFontHeader)+sizeof(FFontTableEntry)* TableCount;
230   Цикл — for (int TableIndex = 0; TableIndex < TableCount; ++TableIndex)
232     Объявляет — size_t TableSize = 0;
234     Объявляет — uint64 aTag = (uint64)CFArrayGetValueAtIndex(Tags, TableIndex);
235     Если (aTag == 'CFF ' && !bContainsCFFTable)
237       Записывает в bContainsCFFTable значение true
240     Объявляет — CFDataRef TableDataRef = CGFontCopyTableForTag(cgFont, aTag);
241     Если (TableDataRef != NULL)
243       Записывает в TableSize значение CFDataGetLength(TableDataRef)
244       Вызывает CFRelease(TableDataRef)
247     Обновляет TotalSize операцией += с (TableSize + 3) & ~3
248     Вызывает TableSizes.Add( TableSize )
251   Вызывает OutBytes.Reserve( TotalSize )
252   Вызывает OutBytes.AddZeroed( TotalSize )
255   Объявляет — uint8* DataStart = OutBytes.GetData();
256   Объявляет — uint8* DataPtr = DataStart;
259   Объявляет — uint16 EntrySelector = 0;
260   Объявляет — uint16 SearchRange = 1;
261   Цикл с условием — while (SearchRange < TableCount >> 1)
263     Операция — EntrySelector++
264     Обновляет SearchRange операцией <<= с 1
266   Обновляет SearchRange операцией <<= с 4
268   Объявляет — uint16 RangeShift = (uint16)((TableCount << 4) - SearchRange);
271   Объявляет — FFontHeader* OffsetTable = (FFontHeader*)DataPtr;
275   Записывает в OffsetTable->Version значение bContainsCFFTable ? 'OTTO' : CFSwapInt16HostToBig(1)
276   Записывает в OffsetTable->NumTables значение CFSwapInt16HostToBig((uint16)TableCount)
277   Записывает в OffsetTable->SearchRange значение CFSwapInt16HostToBig((uint16)SearchRange)
278   Записывает в OffsetTable->EntrySelector значение CFSwapInt16HostToBig((uint16)EntrySelector)
279   Записывает в OffsetTable->RangeShift значение CFSwapInt16HostToBig((uint16)RangeShift)
281   Обновляет DataPtr операцией += с sizeof(FFontHeader)
284   Объявляет — FFontTableEntry* CurrentTableEntry = (FFontTableEntry*)DataPtr;
285   Обновляет DataPtr операцией += с sizeof(FFontTableEntry) * TableCount
287   Цикл — for (int TableIndex = 0; TableIndex < TableCount; ++TableIndex)
289     Объявляет — uint64 aTag = (uint64)CFArrayGetValueAtIndex(Tags, TableIndex);
290     Объявляет — CFDataRef TableDataRef = CGFontCopyTableForTag(cgFont, aTag);
291     Объявляет — uint32 TableSize = CFDataGetLength(TableDataRef);
293     Вызывает FMemory::Memcpy(DataPtr, CFDataGetBytePtr(TableDataRef), TableSize)
295     Записывает в CurrentTableEntry->Tag значение CFSwapInt32HostToBig((uint32_t)aTag)
296     Записывает в CurrentTableEntry->CheckSum значение CFSwapInt32HostToBig(CalcTableCheckSum((uint32 *)DataPtr, TableSize))
298     Объявляет — uint32 Offset = DataPtr - DataStart;
299     Записывает в CurrentTableEntry->Offset значение CFSwapInt32HostToBig((uint32)Offset)
300     Записывает в CurrentTableEntry->Length значение CFSwapInt32HostToBig((uint32)TableSize)
302     Обновляет DataPtr операцией += с (TableSize + 3) & ~3
303     Операция — ++CurrentTableEntry
305     Вызывает CFRelease(TableDataRef)
308   Вызывает CFRelease(cgFont)
```

<a id="sym-1188231"></a>

## FApplePlatformMisc::GetSystemFontBytes

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 313 · function

```
TArray<uint8> FApplePlatformMisc::GetSystemFontBytes()
```

AST с фрагментами · строки 313–331

```
315 Ветка препроцессора — #if PLATFORM_MAC
317   Объявляет — uint32 SystemFontSize = (uint32)[NSFont systemFontSize];
318   Объявляет — NSString* SystemFontName = [NSFont systemFontOfSize:SystemFontSize].fontName;
319   Ветка препроцессора — #elif PLATFORM_TVOS
320     Объявляет — NSString* SystemFontName = [UIFont preferredFontForTextStyle:UIFontTextStyleBody].fontName;
321     Ветка препроцессора — #else
323       Объявляет — uint32 SystemFontSize = (uint32)[UIFont systemFontSize];
324       Объявляет — NSString* SystemFontName = [UIFont systemFontOfSize:SystemFontSize].fontName;
327 Объявляет — TArray<uint8> FontBytes;
328 Вызывает GetBytesForFont(SystemFontName, FontBytes)
330 Возвращает FontBytes
```

<a id="sym-1188232"></a>

## FApplePlatformMisc::GetLocalCurrencyCode

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 333 · function

```
FString FApplePlatformMisc::GetLocalCurrencyCode()
```

Возвращает результат FString с аргументами [[NSLocale currentLocale] objectForKey:NSLocaleCurrencyCode]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 333–336

```
335 Возвращает FString([[NSLocale currentLocale] objectForKey:NSLocaleCurrencyCode])
```

<a id="sym-1188233"></a>

## FApplePlatformMisc::GetLocalCurrencySymbol

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 338 · function

```
FString FApplePlatformMisc::GetLocalCurrencySymbol()
```

Возвращает результат FString с аргументами [[NSLocale currentLocale] objectForKey:NSLocaleCurrencySymbol]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 338–341

```
340 Возвращает FString([[NSLocale currentLocale] objectForKey:NSLocaleCurrencySymbol])
```

<a id="sym-1188234"></a>

## FApplePlatformMisc::IsOSAtLeastVersion

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 343 · function

```
bool FApplePlatformMisc::IsOSAtLeastVersion(const uint32 MacOSVersion[3],const uint32 IOSVersion[3],const uint32 TVOSVersion[3])
```

AST с фрагментами · строки 343–367

```
345 Фрагмент с неоднозначным синтаксисом — NSOperatingSystemVersion CurrentSystemVersion =
346 Ветка препроцессора — #if PLATFORM_MAC
347   Вызывает FMacPlatformMiscEx::GetNSOperatingSystemVersion()
348   Ветка препроцессора — #else
349     Фрагмент с неоднозначным синтаксисом — [NSProcessInfo processInfo].
349     Операция — operatingSystemVersion
352 Объявляет — static const uint32 OSVersion[3] = { (uint32)CurrentSystemVersion.majorVersion, (uint32)CurrentSystemVersion.minorVersion, (uint32)CurrentSystemVersion.patchVersion };
353 Объявляет — const uint32* VersionToCompare = PLATFORM_MAC ? MacOSVersion : (PLATFORM_IOS ? IOSVersion : TVOSVersion);
355 Цикл — for (uint32 Index = 0; Index < 3; Index++)
357   Если (OSVersion[Index] < VersionToCompare[Index])
359     Возвращает false
361   Иначе
361     Если (OSVersion[Index] > VersionToCompare[Index])
363       Возвращает true
366 Возвращает true
```

<a id="sym-1188235"></a>

## FApplePlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 369 · function

```
void FApplePlatformMisc::SetEnvironmentVar(const TCHAR * InVariableName,const TCHAR * Value)
```

AST · строки 369–381

```
371 Объявляет — FString VariableName = InVariableName;
372 Вызывает VariableName.ReplaceInline(TEXT("-"), TEXT("_"))
373 Если (Value == NULL || Value[0] == TEXT('\0'))
375   Вызывает unsetenv(TCHAR_TO_ANSI(*VariableName))
377 Иначе
379   Вызывает setenv(TCHAR_TO_ANSI(*VariableName), TCHAR_TO_ANSI(Value), 1)
```

<a id="sym-1188236"></a>

## FApplePlatformMisc::BeginNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 385 · function

```
void FApplePlatformMisc::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 385–391

```
387 Вызывает FGenericPlatformMisc::BeginNamedEvent(Color, Text)
388 Ветка препроцессора — #if !FRAMEPRO_ENABLED && APPLE_PROFILING_ENABLED
389   Вызывает FApplePlatformDebugEvents::BeginNamedEvent(Color, Text)
```

<a id="sym-1188237"></a>

## FApplePlatformMisc::BeginNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 393 · function

```
void FApplePlatformMisc::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 393–399

```
395 Вызывает FGenericPlatformMisc::BeginNamedEvent(Color, Text)
396 Ветка препроцессора — #if !FRAMEPRO_ENABLED && APPLE_PROFILING_ENABLED
397   Вызывает FApplePlatformDebugEvents::BeginNamedEvent(Color, Text)
```

<a id="sym-1188238"></a>

## FApplePlatformMisc::EndNamedEvent

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 401 · function

```
void FApplePlatformMisc::EndNamedEvent()
```

AST · строки 401–407

```
403 Вызывает FGenericPlatformMisc::EndNamedEvent()
404 Ветка препроцессора — #if !FRAMEPRO_ENABLED && APPLE_PROFILING_ENABLED
405   Вызывает FApplePlatformDebugEvents::EndNamedEvent()
```

<a id="sym-1188239"></a>

## UE::FApplePlatformMisc::NotifyAboutNetworkConnectionCharacteristicsChange

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 423 · function

```
void UE::FApplePlatformMisc::NotifyAboutNetworkConnectionCharacteristicsChange(nw_path_t InPath)
```

AST · строки 423–440

```
425 Объявляет — ::FApplePlatformMisc::FNetworkConnectionCharacteristics Details;
427 Записывает в Details.bSupportsDNS значение nw_path_has_dns(InPath)
428 Записывает в Details.bSupportsIPv4 значение nw_path_has_ipv4(InPath)
429 Записывает в Details.bSupportsIPv6 значение nw_path_has_ipv6(InPath)
430 Записывает в Details.bIsConstrained значение nw_path_is_constrained(InPath)
431 Записывает в Details.bIsExpensive значение nw_path_is_expensive(InPath)
436 Вызывает nw_release(InPath)
438 Записывает в CachedConnectionCharacteristics значение Details
439 Вызывает OnNetworkConnectionCharacteristicsChanged.Broadcast(Details)
```

<a id="sym-1188240"></a>

## UE::FApplePlatformMisc::CheckNetworkConnectionType

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 442 · function

```
ENetworkConnectionType UE::FApplePlatformMisc::CheckNetworkConnectionType()
```

AST с фрагментами · строки 442–503

```
444 Объявляет — nw_path_t MyPath = UE::FApplePlatformMisc::CachedNetworkPath;
445 Если (MyPath == nullptr)
447   Вызывает UE_LOGF(LogInit, Warning, "Network path currently NOT set")
448   Возвращает ENetworkConnectionType::Unknown
451 Объявляет — nw_path_status_t PathStatus = nw_path_get_status(MyPath);
452 Если (PathStatus != nw_path_status_satisfied)
454   Если (PathStatus == nw_path_status_invalid)
456     Вызывает UE_LOGF(LogInit, Warning, "Network path is invalid")
457     Возвращает ENetworkConnectionType::None
463   Объявляет — __block bool HasAnInterface = false;
464   Вызывает nw_path_enumerate_interfaces(MyPath, (nw_path_enumerate_interfaces_block_t) ^ (nw_interface_t Interface) { const char* Name = nw_interface_get_name(Interface); // UE_LOGF(LogIOS, Log, "NW path monitor available interface: %ls", *FString(Name)); HasAnInterface = true; return false; })
472   Если (!HasAnInterface)
474     Возвращает ENetworkConnectionType::AirplaneMode
476   Возвращает ENetworkConnectionType::None
478 Иначе
481   Объявляет — bool bHasActiveWiFiConnection = nw_path_uses_interface_type(MyPath, nw_interface_type_wifi);
482   Объявляет — bool bHasActiveCellConnection = nw_path_uses_interface_type(MyPath, nw_interface_type_cellular);
483   Объявляет — bool bHasActiveWiredConnection = nw_path_uses_interface_type(MyPath, nw_interface_type_wired);
485   Если (bHasActiveWiFiConnection)
487     Возвращает ENetworkConnectionType::WiFi
489   Иначе
489     Если (bHasActiveCellConnection)
491       Возвращает ENetworkConnectionType::Cell
493     Иначе
493       Если (bHasActiveWiredConnection)
495         Возвращает ENetworkConnectionType::Ethernet
497       Иначе
500         Возвращает ENetworkConnectionType::Unknown
```

<a id="sym-1188241"></a>

## FApplePlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 506 · function

```
ENetworkConnectionType FApplePlatformMisc::GetNetworkConnectionType()
```

AST · строки 506–522

```
508 Объявляет — static TOptional<ENetworkConnectionType> ConnectionType = {};
509 Объявляет — static double LastCheckTime = 0;
511 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
512 Объявляет — const double CheckInterval = 0.2;
514 Если (!ConnectionType.IsSet() || CurrentTime >= LastCheckTime + CheckInterval)
516   Записывает в ConnectionType значение UE::FApplePlatformMisc::CheckNetworkConnectionType()
517   Записывает в LastCheckTime значение CurrentTime
520 Вызывает ensure(ConnectionType.IsSet())
521 Возвращает ConnectionType.GetValue()
```

<a id="sym-1188242"></a>

## FApplePlatformMisc::IsDataSavingNetworkConnection

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 524 · function

```
bool FApplePlatformMisc::IsDataSavingNetworkConnection()
```

AST · строки 524–527

```
526 Возвращает GetNetworkConnectionCharacteristics().bIsConstrained
```

<a id="sym-1188243"></a>

## FApplePlatformMisc::GetNetworkConnectionCharacteristics

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 529 · function

```
FApplePlatformMisc::FNetworkConnectionCharacteristics FApplePlatformMisc::GetNetworkConnectionCharacteristics()
```

AST · строки 529–532

```
531 Возвращает UE::FApplePlatformMisc::CachedConnectionCharacteristics
```

<a id="sym-1188244"></a>

## FApplePlatformMisc::HasActiveWiFiConnection

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 534 · function

```
bool FApplePlatformMisc::HasActiveWiFiConnection()
```

AST · строки 534–537

```
536 Возвращает GetNetworkConnectionType() == ENetworkConnectionType::WiFi
```

<a id="sym-1188245"></a>

## FApplePlatformMisc::OnNetworkConnectionCharacteristicsChanged

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 539 · function

```
TMulticastDelegateRegistration<void (FApplePlatformMisc::FNetworkConnectionCharacteristics),FDefaultTSDelegateUserPolicy> & FApplePlatformMisc::OnNetworkConnectionCharacteristicsChanged()
```

Границы Ctags · строки 539–542

```
541 Возвращает UE::FApplePlatformMisc::OnNetworkConnectionCharacteristicsChanged
```

<a id="sym-1188246"></a>

## FApplePlatformMisc::PlatformInit

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 544 · function

```
void FApplePlatformMisc::PlatformInit()
```

AST с фрагментами · строки 544–608

```
547 Записывает в UE::FApplePlatformMisc::PathMonitor значение nw_path_monitor_create()
548 Если (UE::FApplePlatformMisc::PathMonitor == nullptr)
550   Вызывает UE_LOGF(LogApplePlatformMisc, Warning, "Failed to create nw_path_monitor for network monitoring")
552 Иначе
554   Вызывает nw_path_monitor_set_update_handler( UE::FApplePlatformMisc::PathMonitor, ^(nw_path_t InPath) { bool bIsConstrained = nw_path_is_constrained(InPath); bool bIsExpensive = nw_path_is_expensive(InPath); UE_LOGF(LogApplePlatformMisc, Log, "Network path changed (IsConstrained=%d, IsExpensive=%d)", bIsConstrained, bIsExpensive); // cache the path we get if (UE::FApplePlatformMisc::CachedNetworkPath != nullptr) { nw_release(UE::FApplePlatformMisc::CachedNetworkPath); } UE::FApplePlatformMisc::CachedNetworkPath = InPath; nw_retain(UE::FApplePlatformMisc::CachedNetworkPath); ENetworkConnectionType ConnectionType = UE::FApplePlatformMisc::CheckNetworkConnectionType(); if (FTaskGraphInterface::IsRunning()) { if (ConnectionType != UE::FApplePlatformMisc::LastReportedNetworkType) { UE::FApplePlatformMisc::LastReportedNetworkType = ConnectionType; FFunctionGraphTask::CreateAndDispatchWhenReady([ConnectionType]() { FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType); FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType)); }, TStatId(), nullptr, ENamedThreads::GameThread); } // Adding a reference, so path survives to the task body. nw_retain(InPath); FFunctionGraphTask::CreateAndDispatchWhenReady( // nw_path_t is actually a pointer, so captured by value. [InPath] () { UE::FApplePlatformMisc::NotifyAboutNetworkConnectionCharacteristicsChange(InPath); }, TStatId()); } else { // Task graph not running yet (early startup). Set the initial status synchronously so it isn't silently dropped. UE::FApplePlatformMisc::LastReportedNetworkType = ConnectionType; FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType)); } } )
602   Вызывает nw_path_monitor_set_queue(UE::FApplePlatformMisc::PathMonitor, dispatch_get_main_queue())
603   Вызывает nw_path_monitor_start(UE::FApplePlatformMisc::PathMonitor)
```

<a id="sym-1188247"></a>

## FApplePlatformMisc::PlatformInit::__anon51791b4f0102

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 578 · function

```
FApplePlatformMisc::PlatformInit::__anon51791b4f0102()
```

Лямбда AST · строки 578–581

```
578 Захват лямбды — [ConnectionType]
579 Вызывает FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType)
580 Вызывает FPlatformMisc::SetNetworkConnectionStatus(FPlatformMisc::NetworkConnectionTypeToStatus(ConnectionType))
```

<a id="sym-1188248"></a>

## FApplePlatformMisc::PlatformInit::__anon51791b4f0202

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 589 · function

```
FApplePlatformMisc::PlatformInit::__anon51791b4f0202()
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [InPath]
590 Вызывает UE::FApplePlatformMisc::NotifyAboutNetworkConnectionCharacteristicsChange(InPath)
```

<a id="sym-1188249"></a>

## FApplePlatformMisc::PlatformTearDown

Source/Runtime/Core/Private/Apple/ApplePlatformMisc.cpp, строка 610 · function

```
void FApplePlatformMisc::PlatformTearDown()
```

AST · строки 610–624

```
612 Если (UE::FApplePlatformMisc::PathMonitor != nullptr)
614   Вызывает nw_path_monitor_cancel(UE::FApplePlatformMisc::PathMonitor)
615   Вызывает nw_release(UE::FApplePlatformMisc::PathMonitor)
616   Записывает в UE::FApplePlatformMisc::PathMonitor значение nullptr
619 Если (UE::FApplePlatformMisc::CachedNetworkPath != nullptr)
621   Вызывает nw_release(UE::FApplePlatformMisc::CachedNetworkPath)
622   Записывает в UE::FApplePlatformMisc::CachedNetworkPath значение nullptr
```

<a id="sym-1188250"></a>

## FApplePlatformProcess::UserDir

Source/Runtime/Core/Private/Apple/ApplePlatformProcess.cpp, строка 10 · function

```
const TCHAR * FApplePlatformProcess::UserDir()
```

AST с фрагментами · строки 10–21

```
12 Объявляет — static TCHAR Result[FPlatformMisc::GetMaxPathLength()] = TEXT("");
13 Если (!Result[0])
15   Операция — SCOPED_AUTORELEASE_POOL
16   Объявляет — NSString *DocumentsFolder = [NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex: 0]; FPlatformString::CFStringToTCHAR((CFStringRef)DocumentsFolder, Result);
18   Вызывает FCString::Strcat(Result, TEXT("/"))
20 Возвращает Result
```

<a id="sym-1188251"></a>

## FApplePlatformProcess::UserTempDir

Source/Runtime/Core/Private/Apple/ApplePlatformProcess.cpp, строка 23 · function

```
const TCHAR * FApplePlatformProcess::UserTempDir()
```

AST · строки 23–36

```
25 Объявляет — static FString TempDir;
26 Если (!TempDir.Len())
29   Ветка препроцессора — #if IS_PROGRAM
30     Записывает в TempDir значение getenv("TMPDIR")
31     Ветка препроцессора — #else
32       Записывает в TempDir значение NSTemporaryDirectory()
35 Возвращает *TempDir
```

<a id="sym-1188252"></a>

## FApplePlatformProcess::UserSettingsDir

Source/Runtime/Core/Private/Apple/ApplePlatformProcess.cpp, строка 38 · function

```
const TCHAR * FApplePlatformProcess::UserSettingsDir()
```

Возвращает результат ApplicationSettingsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает ApplicationSettingsDir()
```

<a id="sym-1188253"></a>

## FApplePlatformProcess::UserHomeDir

Source/Runtime/Core/Private/Apple/ApplePlatformProcess.cpp, строка 43 · function

```
const TCHAR * FApplePlatformProcess::UserHomeDir()
```

AST · строки 43–52

```
45 Объявляет — static TCHAR Result[FPlatformMisc::GetMaxPathLength()] = TEXT("");
46 Если (!Result[0])
48   Операция — SCOPED_AUTORELEASE_POOL
49   Вызывает FPlatformString::CFStringToTCHAR((CFStringRef)NSHomeDirectory(), Result)
51 Возвращает Result
```

<a id="sym-1188254"></a>

## FApplePlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Private/Apple/ApplePlatformProcess.cpp, строка 54 · function

```
const TCHAR * FApplePlatformProcess::ApplicationSettingsDir()
```

AST с фрагментами · строки 54–66

```
56 Объявляет — static TCHAR Result[FPlatformMisc::GetMaxPathLength()] = TEXT("");
57 Если (!Result[0])
59   Операция — SCOPED_AUTORELEASE_POOL
60   Объявляет — NSString *ApplicationSupportFolder = [NSSearchPathForDirectoriesInDomains(NSApplicationSupportDirectory, NSUserDomainMask, YES) objectAtIndex: 0]; FPlatformString::CFStringToTCHAR((CFStringRef)ApplicationSupportFolder, Result);
63   Вызывает FCString::Strcat(Result, TEXT("/Epic/"))
65 Возвращает Result
```

<a id="sym-1188255"></a>

## FApplePlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Private/Apple/ApplePlatformProcess.cpp, строка 68 · function

```
FString FApplePlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

AST с фрагментами · строки 68–84

```
70 Объявляет — TCHAR Result[FPlatformMisc::GetMaxPathLength()] = TEXT("");
71 Операция — SCOPED_AUTORELEASE_POOL
72 Объявляет — NSString* ApplicationSupportFolder = [NSSearchPathForDirectoriesInDomains(NSApplicationSupportDirectory, NSUserDomainMask, YES) objectAtIndex:0]; FPlatformString::CFStringToTCHAR((CFStringRef) ApplicationSupportFolder, Result);
74 Если (Settings.bIsEpic)
77   Вызывает FCString::Strcat(Result, TEXT("/Epic/"))
79 Иначе
81   Вызывает FCString::Strcat(Result, TEXT("/"))
83 Возвращает FString(Result)
```

<a id="sym-1188256"></a>

## CanProcessStackWalk

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 46 · function

```
bool CanProcessStackWalk(ANSICHAR * HumanReadableString=nullptr,SIZE_T HumanReadableStringSize=0)
```

AST · строки 46–57

```
48 Если (GStackWalkInProgress)
50   Если (HumanReadableString && HumanReadableStringSize > 0)
52     Вызывает FCStringAnsi::Strncpy(HumanReadableString, "[stack walker re-entered; skipping]\n", HumanReadableStringSize)
54   Возвращает false
56 Возвращает true
```

<a id="sym-1188257"></a>

## GetModuleImageSize

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 60 · function

```
int32 GetModuleImageSize(const struct mach_header * Header)
```

AST · строки 60–86

```
62 Объявляет — struct load_command *CurrentCommand = (struct load_command *)( (char *)Header + sizeof(struct mach_header_64) );
63 Объявляет — int32 ModuleSize = 0;
66 Если ( Header->magic != MH_MAGIC_64 )
67   Возвращает 0
69 Цикл — for( int32 i = 0; i < Header->ncmds; i++ )
71   Если ( CurrentCommand->cmd == LC_SEGMENT )
73     Объявляет — struct segment_command *SegmentCommand = (struct segment_command *) CurrentCommand;
74     Обновляет ModuleSize операцией += с SegmentCommand->vmsize
76   Иначе
76     Если ( CurrentCommand->cmd == LC_SEGMENT_64 )
78       Объявляет — struct segment_command_64 *SegmentCommand = (struct segment_command_64 *) CurrentCommand;
79       Обновляет ModuleSize операцией += с SegmentCommand->vmsize
82   Записывает в CurrentCommand значение (struct load_command *)( (char *)CurrentCommand + CurrentCommand->cmdsize )
85 Возвращает ModuleSize
```

<a id="sym-1188258"></a>

## GetModuleTimeStamp

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 88 · function

```
int32 GetModuleTimeStamp(const struct mach_header * Header)
```

AST · строки 88–109

```
90 Объявляет — struct load_command *CurrentCommand = (struct load_command *)( (char *)Header + sizeof(struct mach_header_64) );
91 Объявляет — int32 ModuleSize = 0;
94 Если ( Header->magic != MH_MAGIC_64 )
95   Возвращает 0
97 Цикл — for( int32 i = 0; i < Header->ncmds; i++ )
99   Если ( CurrentCommand->cmd == LC_LOAD_DYLIB )
101     Объявляет — struct dylib_command *DylibCommand = (struct dylib_command *) CurrentCommand;
102     Возвращает DylibCommand->dylib.timestamp
105   Записывает в CurrentCommand значение (struct load_command *)( (char *)CurrentCommand + CurrentCommand->cmdsize )
108 Возвращает 0
```

<a id="sym-1188259"></a>

## AsyncSafeProgramCounterToSymbolInfo

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 111 · function

```
void AsyncSafeProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

AST · строки 111–182

```
114 Записывает в out_SymbolInfo.ProgramCounter значение ProgramCounter
116 Объявляет — Dl_info DylibInfo;
117 Объявляет — int32 Result = dladdr((const void*)ProgramCounter, &DylibInfo);
118 Если (Result == 0)
120   Завершает вызов без значения
123 Ветка препроцессора — #if PLATFORM_MAC && IS_PROGRAM // On the Mac the crash report client can resymbolise
124   Если (DylibInfo.dli_sname)
127     Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "%s ", DylibInfo.dli_sname)
129   Иначе
132     Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "[Unknown]() ")
134   Ветка препроцессора — #else // But on iOS the best we can do is demangle
135     Объявляет — int32 Status = 0;
136     Объявляет — ANSICHAR* DemangledName = nullptr;
140     Объявляет — size_t DemangledNameLen = 65536;
141     Объявляет — static ANSICHAR DemangledNameBuffer[65536]= {0};
142     Записывает в DemangledName значение abi::__cxa_demangle(DylibInfo.dli_sname, DemangledNameBuffer, &DemangledNameLen, &Status)
144     Если (DemangledName)
147       Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "%s ", DemangledName)
149     Иначе
149       Если (DylibInfo.dli_sname && strchr(DylibInfo.dli_sname, ']'))
152         Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "%s ", DylibInfo.dli_sname)
154       Иначе
154         Если (DylibInfo.dli_sname)
157           Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "%s() ", DylibInfo.dli_sname)
159         Иначе
162           Вызывает FCStringAnsi::Sprintf(out_SymbolInfo.FunctionName, "[Unknown]() ")
167 Вызывает FCStringAnsi::Strcat(out_SymbolInfo.Filename, "Unknown")
168 Записывает в out_SymbolInfo.LineNumber значение 0
171 Объявляет — ANSICHAR* DylibPath = (ANSICHAR*)DylibInfo.dli_fname;
172 Объявляет — ANSICHAR* DylibName = FCStringAnsi::Strrchr(DylibPath, '/');
173 Если (DylibName)
175   Обновляет DylibName операцией += с 1
177 Иначе
179   Записывает в DylibName значение DylibPath
181 Вызывает FCStringAnsi::Strcpy(out_SymbolInfo.ModuleName, DylibName)
```

<a id="sym-1188260"></a>

## FApplePlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 184 · function

```
uint32 FApplePlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 184–200

```
188 Если ( BackTrace == nullptr || MaxDepth == 0 )
190   Возвращает 0
193 Ветка препроцессора — #if PLATFORM_MAC && !defined(USE_UNTESTED_PL_CRASHREPORTER)
194   Если (Context)
196     Возвращает plcrashreporter_backtrace((void**)BackTrace, MaxDepth)
199 Возвращает backtrace((void**)BackTrace, MaxDepth)
```

<a id="sym-1188261"></a>

## FApplePlatformStackWalk::ProgramCounterToHumanReadableString

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 202 · function

```
bool FApplePlatformStackWalk::ProgramCounterToHumanReadableString(int32 CurrentCallDepth,uint64 ProgramCounter,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,FGenericCrashContext * Context)
```

AST · строки 202–264

```
218 Объявляет — Dl_info DylibInfo;
219 Объявляет — int32 Result = dladdr((const void*)ProgramCounter, &DylibInfo);
220 Если (Result == 0)
222   Возвращает false
225 Объявляет — FProgramCounterSymbolInfo SymbolInfo;
226 Если (!Context)
228   Вызывает ProgramCounterToSymbolInfo( ProgramCounter, SymbolInfo )
230 Иначе
232   Вызывает AsyncSafeProgramCounterToSymbolInfo(ProgramCounter, SymbolInfo)
235 Объявляет — ANSICHAR TempArray[MAX_SPRINTF];
238 Вызывает FCStringAnsi::Sprintf(TempArray, "0x%08x %s!%s ", (uint32)ProgramCounter, SymbolInfo.ModuleName, SymbolInfo.FunctionName)
240 Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempArray)
244 Объявляет — ANSICHAR FileNameLine[MAX_SPRINTF];
246 Если (SymbolInfo.LineNumber == 0)
249   Вызывает FCStringAnsi::Sprintf(FileNameLine, " [UnknownFile]) ", ProgramCounter)
251 Иначе
254   Вызывает FCStringAnsi::Sprintf(FileNameLine, " [%s:%d] ", SymbolInfo.Filename, SymbolInfo.LineNumber)
257 Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, FileNameLine)
261 Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, "\r")
263 Возвращает true
```

<a id="sym-1188262"></a>

## FApplePlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 266 · function

```
void FApplePlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

AST · строки 266–273

```
268 Объявляет — bool bOK = FApplePlatformSymbolication::SymbolInfoForAddress(ProgramCounter, out_SymbolInfo);
269 Если (!bOK)
271   Вызывает AsyncSafeProgramCounterToSymbolInfo(ProgramCounter, out_SymbolInfo)
```

<a id="sym-1188263"></a>

## FApplePlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 275 · function

```
int32 FApplePlatformStackWalk::GetProcessModuleCount()
```

AST · строки 275–278

```
277 Возвращает (int32)_dyld_image_count()
```

<a id="sym-1188264"></a>

## FApplePlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 280 · function

```
int32 FApplePlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

AST · строки 280–358

```
282 Объявляет — int32 ModuleCount = GetProcessModuleCount();
284 Объявляет — TArray<FStackWalkModuleInfo> TempModules;
285 Вызывает TempModules.Reserve(ModuleCount)
297 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < ModuleCount; ModuleIndex++)
299   Объявляет — const struct mach_header* Header = _dyld_get_image_header(ModuleIndex);
300   Объявляет — const ANSICHAR* ImageName = _dyld_get_image_name(ModuleIndex);
302   Если (Header && ImageName)
304     Объявляет — FStackWalkModuleInfo Info;
305     Объявляет — Dl_info DylibInfo;
306     Если (dladdr((const void*)Header, &DylibInfo) && DylibInfo.dli_fbase)
308       Записывает в Info.BaseOfImage значение (uint64)DylibInfo.dli_fbase
310     Иначе
314       Записывает в Info.BaseOfImage значение (uint64)Header
317     Записывает в Info.ImageSize значение 0
319     Вызывает FCString::Strcpy(Info.ImageName, ANSI_TO_TCHAR(ImageName))
320     Вызывает FCString::Strcpy(Info.LoadedImageName, ANSI_TO_TCHAR(ImageName))
321     Вызывает FCString::Strcpy(Info.ModuleName, ANSI_TO_TCHAR(ImageName))
322     Записывает в Info.PdbAge значение 0
323     Записывает в Info.PdbSig значение 0
324     Вызывает FMemory::Memzero(&Info.PdbSig70, sizeof(Info.PdbSig70))
325     Записывает в Info.TimeDateStamp значение GetModuleTimeStamp(Header)
327     Вызывает TempModules.Add(Info)
331 Вызывает TempModules.Sort([](const FStackWalkModuleInfo& A, const FStackWalkModuleInfo& B) { return A.BaseOfImage < B.BaseOfImage; })
336 Цикл — for (int32 Idx = 0; Idx < TempModules.Num(); Idx++)
338   Если (Idx + 1 < TempModules.Num())
340     Объявляет — uint64 CurrentBase = TempModules[Idx].BaseOfImage;
341     Объявляет — uint64 NextBase = TempModules[Idx + 1].BaseOfImage;
343     Записывает в TempModules[Idx].ImageSize значение (uint32)(NextBase - CurrentBase)
345   Иначе
347     Записывает в TempModules[Idx].ImageSize значение 0xFFFFFFFF
351 Объявляет — int32 SignatureCount = FMath::Min(TempModules.Num(), ModuleSignaturesSize);
352 Цикл — for (int32 Idx = 0; Idx < SignatureCount; Idx++)
354   Записывает в ModuleSignatures[Idx] значение TempModules[Idx]
357 Возвращает SignatureCount
```

<a id="sym-1188265"></a>

## FApplePlatformStackWalk::GetProcessModuleSignatures::__anon9911ee880102

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 332 · function

```
FApplePlatformStackWalk::GetProcessModuleSignatures::__anon9911ee880102(const FStackWalkModuleInfo& A, const FStackWalkModuleInfo& B)
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — []
333 Возвращает A.BaseOfImage < B.BaseOfImage
```

<a id="sym-1188266"></a>

## RaiseSIGUSR2ForThreadAndWait

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 379 · function

```
void RaiseSIGUSR2ForThreadAndWait(uint32 ThreadId)
```

AST · строки 379–401

```
381 Если (pthread_kill(pthread_from_mach_thread_np(ThreadId), SIGUSR2) == 0)
383   Объявляет — float MaxWaitTime = CVarApplePlatformThreadCallStackMaxWait.AsVariable()->GetFloat();
384   Объявляет — float TotalWaitTime = 0.0f;
387   Цикл с условием — while (GThreadCallStackInUse)
389     Если (TotalWaitTime > MaxWaitTime)
392       Записывает в *(int*)0x10 значение 0x11
397     Вызывает usleep(1000)
398     Обновляет TotalWaitTime операцией += с 0.001f
```

<a id="sym-1188267"></a>

## FApplePlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 404 · function

```
void FApplePlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

AST · строки 404–428

```
406 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
408   Завершает вызов без значения
410 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
413 Ветка препроцессора — #if PLATFORM_MAC
414   Если (CVarApplePlatformThreadCallStackEnabled.AsVariable()->GetInt())
416     Объявляет — FScopeLock Lock(&GThreadCallStackMutex);
418     Записывает в GThreadCallStack значение HumanReadableString
419     Записывает в GThreadCallStackSize значение HumanReadableStringSize
420     Записывает в GThreadCallStackInUse значение true
422     Вызывает RaiseSIGUSR2ForThreadAndWait(ThreadId)
424     Записывает в GThreadCallStack значение nullptr
425     Записывает в GThreadCallStackSize значение 0
```

<a id="sym-1188268"></a>

## FApplePlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 430 · function

```
uint32 FApplePlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 430–454

```
433 Ветка препроцессора — #if PLATFORM_MAC
434   Записывает в GThreadBackTraceCount значение 0
436   Если (CVarApplePlatformThreadCallStackEnabled.AsVariable()->GetInt())
438     Объявляет — FScopeLock Lock(&GThreadCallStackMutex);
440     Записывает в GThreadBackTrace значение BackTrace
441     Записывает в GThreadCallStackSize значение MaxDepth
442     Записывает в GThreadCallStackInUse значение true
444     Вызывает RaiseSIGUSR2ForThreadAndWait(ThreadId)
446     Записывает в GThreadBackTrace значение nullptr
447     Записывает в GThreadCallStackSize значение 0
450   Возвращает GThreadBackTraceCount
451   Ветка препроцессора — #else
452     Возвращает 0
```

<a id="sym-1188269"></a>

## CreateExceptionInfoString

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 456 · function

```
void CreateExceptionInfoString(int32 Signal,struct __siginfo * Info)
```

AST с фрагментами · строки 456–493

```
458 Объявляет — FString ErrorString = "Unhandled Exception: ";
460 Операция — #define HANDLE_CASE(a,b) case a: ErrorString += TEXT(#a #b); break;
462 Выбор ветви — switch (Signal)
464   Ветка SIGSEGV
465     Обновляет ErrorString операцией += с TEXT("SIGSEGV segmentation violation at address ")
466     Обновляет ErrorString операцией += с FString::Printf(TEXT("0x%016" UINT64_x_FMT), (uint64)(uint32*)Info->si_addr)
467     Выходит из ближайшего цикла или switch — break;
468   Ветка SIGBUS
469     Обновляет ErrorString операцией += с TEXT("SIGBUS bus error at address ")
470     Обновляет ErrorString операцией += с FString::Printf(TEXT("0x%016" UINT64_x_FMT), (uint64)(uint32*)Info->si_addr)
471     Выходит из ближайшего цикла или switch — break;
473     Вызывает HANDLE_CASE(SIGINT, "interrupt program")
474     Вызывает HANDLE_CASE(SIGQUIT, "quit program")
475     Вызывает HANDLE_CASE(SIGILL, "illegal instruction")
476     Вызывает HANDLE_CASE(SIGTRAP, "trace trap")
477     Вызывает HANDLE_CASE(SIGABRT, "abort() call")
478     Вызывает HANDLE_CASE(SIGFPE, "floating-point exception")
479     Вызывает HANDLE_CASE(SIGKILL, "kill program")
480     Вызывает HANDLE_CASE(SIGSYS, "non-existent system call invoked")
481     Вызывает HANDLE_CASE(SIGPIPE, "write on a pipe with no reader")
482     Вызывает HANDLE_CASE(SIGTERM, "software termination signal")
483     Вызывает HANDLE_CASE(SIGSTOP, "stop")
485   Ветка default
486     Обновляет ErrorString операцией += с FString::Printf(TEXT("0x%08x"), (uint32)Signal)
489 Ветка препроцессора — #if WITH_EDITORONLY_DATA
490   Вызывает FCString::Strncpy(GErrorExceptionDescription, *ErrorString, FMath::Min(ErrorString.Len() + 1, (int32)UE_ARRAY_COUNT(GErrorExceptionDescription)))
492 Операция — #undef HANDLE_CASE
```

<a id="sym-1188270"></a>

## ReportCrash

Source/Runtime/Core/Private/Apple/ApplePlatformStackWalk.cpp, строка 495 · function

```
int32 ReportCrash(ucontext_t * Context,int32 Signal,struct __siginfo * Info)
```

AST · строки 495–519

```
497 Объявляет — static bool GAlreadyCreatedMinidump = false;
501 Если ( GAlreadyCreatedMinidump == false )
503   Записывает в GAlreadyCreatedMinidump значение true
506   Объявляет — const SIZE_T StackTraceSize = 65535;
507   Объявляет — static ANSICHAR StackTrace[ StackTraceSize ];
508   Записывает в StackTrace[0] значение 0
511   Вызывает FPlatformStackWalk::StackWalkAndDump( StackTrace, StackTraceSize, Info->si_addr, Context )
512   Ветка препроцессора — #if WITH_EDITORONLY_DATA
513     Вызывает FCString::StrncatTruncateDest( GErrorHist, UE_ARRAY_COUNT(GErrorHist), ANSI_TO_TCHAR(StackTrace) )
514     Вызывает CreateExceptionInfoString(Signal, Info)
518 Возвращает 0
```

<a id="sym-1188271"></a>

## FApplePlatformString::CFStringToTCHAR

Source/Runtime/Core/Private/Apple/ApplePlatformString.cpp, строка 17 · function

```
void FApplePlatformString::CFStringToTCHAR(CFStringRef CFStr,TCHAR * TChar)
```

AST · строки 17–23

```
19 Объявляет — const SIZE_T Length = CFStringGetLength( CFStr );
20 Объявляет — CFRange Range = CFRangeMake( 0, Length );
21 Вызывает CFStringGetBytes( CFStr, Range, sizeof( TCHAR ) == 4 ? kCFStringEncodingUTF32LE : kCFStringEncodingUnicode, '?', false, ( uint8 *)TChar, Length * sizeof( TCHAR ) + 1, NULL )
22 Записывает в TChar[Length] значение 0
```

<a id="sym-1188272"></a>

## FApplePlatformString::TCHARToCFString

Source/Runtime/Core/Private/Apple/ApplePlatformString.cpp, строка 25 · function

```
CFStringRef FApplePlatformString::TCHARToCFString(const TCHAR * TChar)
```

AST · строки 25–32

```
27 Объявляет — const SIZE_T Length = Strlen( TChar );
28 Объявляет — CFStringRef String = CFStringCreateWithBytes( kCFAllocatorDefault, ( const uint8 *)TChar, Length * sizeof( TCHAR ), sizeof( TCHAR ) == 4 ? kCFStringEncodingUTF32LE : kCFStringEncodingUnicode, false );
30 Вызывает ensureMsgf(String, TEXT("Failed to allocated CFString for '%s' -- Length id %zu"), TChar ? TChar : TEXT("nullptr"), Length)
31 Возвращает String
```

<a id="sym-1188273"></a>

## FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 94 · function

```
FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase()
```

AST · строки 94–99

```
96 Записывает в GenericDB значение MakeShareable( new FGenericPlatformSymbolDatabase() )
97 Записывает в AppleDB.Buffer0 значение nullptr
98 Записывает в AppleDB.Buffer1 значение nullptr
```

<a id="sym-1188274"></a>

## FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 101 · function

```
FApplePlatformSymbolDatabase::FApplePlatformSymbolDatabase(FApplePlatformSymbolDatabase const & Other)
```

AST с фрагментами · строки 101–104

```
103 Фрагмент с неоднозначным синтаксисом — operator=(Other)
103 Операция — ;
```

<a id="sym-1188275"></a>

## FApplePlatformSymbolDatabase::~FApplePlatformSymbolDatabase

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 106 · function

```
FApplePlatformSymbolDatabase::~FApplePlatformSymbolDatabase()
```

AST · строки 106–115

```
108 Если (GCoreSymbolicationHandle && !CSIsNull(AppleDB))
110   Вызывает CSRelease(AppleDB)
112 Записывает в AppleDB.Buffer0 значение nullptr
113 Записывает в AppleDB.Buffer1 значение nullptr
114 Записывает в GenericDB значение nullptr
```

<a id="sym-1188276"></a>

## FApplePlatformSymbolDatabase::operator =

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 117 · function

```
FApplePlatformSymbolDatabase & FApplePlatformSymbolDatabase::operator =(FApplePlatformSymbolDatabase const & Other)
```

Границы Ctags · строки 117–129

```
119 Если (this != &Other)
121   Записывает в GenericDB значение Other.GenericDB
122   Записывает в AppleDB значение Other.AppleDB
123   Если (AppleDB.Buffer0 != nullptr && AppleDB.Buffer1 != nullptr)
125     Вызывает CSRetain(AppleDB)
128 Возвращает *this
```

<a id="sym-1188277"></a>

## FApplePlatformSymbolication::EnableCoreSymbolication

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 131 · function

```
void FApplePlatformSymbolication::EnableCoreSymbolication(bool const bEnable)
```

AST · строки 131–240

```
133 Записывает в GAllowApplePlatformSymbolication значение bEnable
134 Если (bEnable && !GCoreSymbolicationHandle)
136   Записывает в GCoreSymbolicationHandle значение FPlatformProcess::GetDllHandle(TEXT("/System/Library/PrivateFrameworks/CoreSymbolication.framework/Versions/Current/CoreSymbolication"))
137   Если (GCoreSymbolicationHandle)
139     Записывает в CSEqual значение (CSEqualPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSEqual"))
140     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSEqual != nullptr)
142     Записывает в CSIsNull значение (CSIsNullPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSIsNull"))
143     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSIsNull != nullptr)
145     Записывает в CSRelease значение (CSReleasePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSRelease"))
146     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSRelease != nullptr)
148     Записывает в CSRetain значение (CSRetainPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSRetain"))
149     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSRetain != nullptr)
151     Записывает в CSSymbolicatorCreateWithPid значение (CSSymbolicatorCreateWithPidPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorCreateWithPid"))
152     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorCreateWithPid != nullptr)
154     Записывает в CSSymbolicatorCreateWithPathAndArchitecture значение (CSSymbolicatorCreateWithPathAndArchitecturePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorCreateWithPathAndArchitecture"))
155     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorCreateWithPathAndArchitecture != nullptr)
157     Записывает в CSSymbolicatorGetSymbolWithAddressAtTime значение (CSSymbolicatorGetSymbolWithAddressAtTimePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorGetSymbolWithAddressAtTime"))
158     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorGetSymbolWithAddressAtTime != nullptr)
160     Записывает в CSSymbolicatorGetSourceInfoWithAddressAtTime значение (CSSymbolicatorGetSourceInfoWithAddressAtTimePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorGetSourceInfoWithAddressAtTime"))
161     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorGetSourceInfoWithAddressAtTime != nullptr)
163     Записывает в CSSymbolicatorGetSymbolOwnerWithUUIDAtTime значение (CSSymbolicatorGetSymbolOwnerWithUUIDAtTimePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorGetSymbolOwnerWithUUIDAtTime"))
164     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorGetSymbolOwnerWithUUIDAtTime != nullptr)
166     Записывает в CSSymbolicatorGetSymbolOwner значение (CSSymbolicatorGetSymbolOwnerPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorGetSymbolOwner"))
167     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorGetSymbolOwner != nullptr)
169     Записывает в CSSymbolicatorForeachSymbolAtTime значение (CSSymbolicatorForeachSymbolAtTimePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolicatorForeachSymbolAtTime"))
170     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolicatorForeachSymbolAtTime != nullptr)
172     Записывает в CSSymbolGetName значение (CSSymbolGetNamePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolGetName"))
173     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolGetName != nullptr)
175     Записывает в CSSymbolGetRange значение (CSSymbolGetRangePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolGetRange"))
176     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolGetRange != nullptr)
178     Записывает в CSSourceInfoGetSymbolOwner значение (CSSourceInfoGetSymbolOwnerPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSourceInfoGetSymbolOwner"))
179     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSourceInfoGetSymbolOwner != nullptr)
181     Записывает в CSSymbolGetSymbolOwner значение (CSSymbolGetSymbolOwnerPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolGetSymbolOwner"))
182     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolGetSymbolOwner != nullptr)
184     Записывает в CSSymbolOwnerGetBaseAddress значение (CSSymbolOwnerGetBaseAddressPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolOwnerGetBaseAddress"))
185     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolOwnerGetBaseAddress != nullptr)
187     Записывает в CSSymbolForeachSourceInfo значение (CSSymbolForeachSourceInfoPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolForeachSourceInfo"))
188     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolForeachSourceInfo != nullptr)
190     Записывает в CSSymbolOwnerGetName значение (CSSymbolOwnerGetNamePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolOwnerGetName"))
191     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolOwnerGetName != nullptr)
193     Записывает в CSSymbolOwnerGetUUID значение (CSSymbolOwnerGetUUIDPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSymbolOwnerGetUUID"))
194     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSymbolOwnerGetUUID != nullptr)
196     Записывает в CSSourceInfoGetLineNumber значение (CSSourceInfoGetLineNumberPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSourceInfoGetLineNumber"))
197     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSourceInfoGetLineNumber != nullptr)
199     Записывает в CSSourceInfoGetPath значение (CSSourceInfoGetPathPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSourceInfoGetPath"))
200     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSourceInfoGetPath != nullptr)
202     Записывает в CSSourceInfoGetRange значение (CSSourceInfoGetRangePtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSourceInfoGetRange"))
203     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSourceInfoGetRange != nullptr)
205     Записывает в CSSourceInfoGetSymbol значение (CSSourceInfoGetSymbolPtr)FPlatformProcess::GetDllExport(GCoreSymbolicationHandle, TEXT("CSSourceInfoGetSymbol"))
206     Обновляет GAllowApplePlatformSymbolication операцией &= с (CSSourceInfoGetSymbol != nullptr)
208   Иначе
210     Записывает в GAllowApplePlatformSymbolication значение false
213 Иначе
213   Если (!bEnable && GCoreSymbolicationHandle)
215     Записывает в CSIsNull значение nullptr
216     Записывает в CSRelease значение nullptr
217     Записывает в CSRetain значение nullptr
218     Записывает в CSSymbolicatorCreateWithPid значение nullptr
219     Записывает в CSSymbolicatorCreateWithPathAndArchitecture значение nullptr
220     Записывает в CSSymbolicatorGetSymbolWithAddressAtTime значение nullptr
221     Записывает в CSSymbolicatorGetSourceInfoWithAddressAtTime значение nullptr
222     Записывает в CSSymbolicatorGetSymbolOwnerWithUUIDAtTime значение nullptr
223     Записывает в CSSymbolicatorGetSymbolOwner значение nullptr
224     Записывает в CSSymbolicatorForeachSymbolAtTime значение nullptr
225     Записывает в CSSymbolGetName значение nullptr
226     Записывает в CSSymbolGetRange значение nullptr
227     Записывает в CSSourceInfoGetSymbolOwner значение nullptr
228     Записывает в CSSymbolGetSymbolOwner значение nullptr
229     Записывает в CSSymbolForeachSourceInfo значение nullptr
230     Записывает в CSSymbolOwnerGetName значение nullptr
231     Записывает в CSSymbolOwnerGetUUID значение nullptr
232     Записывает в CSSymbolOwnerGetBaseAddress значение nullptr
233     Записывает в CSSourceInfoGetLineNumber значение nullptr
234     Записывает в CSSourceInfoGetPath значение nullptr
235     Записывает в CSSourceInfoGetRange значение nullptr
236     Записывает в CSSourceInfoGetSymbol значение nullptr
237     Вызывает FPlatformProcess::FreeDllHandle(GCoreSymbolicationHandle)
238     Записывает в GCoreSymbolicationHandle значение nullptr
```

<a id="sym-1188278"></a>

## FApplePlatformSymbolication::LoadSymbolDatabaseForBinary

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 242 · function

```
bool FApplePlatformSymbolication::LoadSymbolDatabaseForBinary(FString SourceFolder,FString BinaryPath,FString BinarySignature,TOptional<FString> Architecture,FApplePlatformSymbolDatabase & OutDatabase)
```

AST · строки 242–288

```
244 Объявляет — bool bOK = FGenericPlatformSymbolication::LoadSymbolDatabaseForBinary(SourceFolder, BinaryPath, BinarySignature, Architecture, *OutDatabase.GenericDB);
245 Если (!bOK && GAllowApplePlatformSymbolication && (IFileManager::Get().FileSize(*BinaryPath) > 0))
247   Объявляет — CSSymbolicatorRef Symbolicator = OutDatabase.AppleDB;
248   Если ( CSIsNull(Symbolicator) && (!Architecture.IsSet() || *Architecture == TEXT("X86-64")))
250     Записывает в Symbolicator значение CSSymbolicatorCreateWithPathAndArchitecture(TCHAR_TO_UTF8(*BinaryPath), CPU_TYPE_X86_64)
252   Если (CSIsNull(Symbolicator) && (!Architecture.IsSet() || *Architecture == TEXT("ARM-64")))
254     Записывает в Symbolicator значение CSSymbolicatorCreateWithPathAndArchitecture(TCHAR_TO_UTF8(*BinaryPath), CPU_TYPE_ARM64)
256   Если ( !CSIsNull(Symbolicator) )
258     Если (BinarySignature.Len())
260       Объявляет — CFUUIDRef UUID = CFUUIDCreateFromString(kCFAllocatorDefault, (CFStringRef)BinarySignature.GetNSString());
261       Вызывает check(UUID)
263       Объявляет — CSSymbolOwnerRef SymbolOwner = CSSymbolicatorGetSymbolOwnerWithUUIDAtTime(Symbolicator, UUID, kCSNow);
264       Записывает в bOK значение (!CSIsNull(SymbolOwner))
265       Записывает в OutDatabase.GenericDB->Signature значение BinarySignature
267     Иначе
269       Объявляет — CSSymbolOwnerRef SymbolOwner = CSSymbolicatorGetSymbolOwner(Symbolicator);
270       Если (!CSIsNull(SymbolOwner))
272         Объявляет — CFUUIDRef OwnerUUID = CSSymbolOwnerGetUUID(SymbolOwner);
273         Объявляет — CFStringRef String = CFUUIDCreateString(kCFAllocatorDefault, OwnerUUID);
274         Вызывает check(String)
275         Записывает в OutDatabase.GenericDB->Signature значение FString((NSString*)String)
276         Вызывает CFRelease(String)
277         Записывает в bOK значение true
281     Если (bOK)
283       Записывает в OutDatabase.AppleDB значение Symbolicator
287 Возвращает bOK
```

<a id="sym-1188279"></a>

## FApplePlatformSymbolication::SaveSymbolDatabaseForBinary

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 290 · function

```
bool FApplePlatformSymbolication::SaveSymbolDatabaseForBinary(FString TargetFolder,FString InName,FString BinarySignature,FApplePlatformSymbolDatabase & Database)
```

AST с фрагментами · строки 290–391

```
292 Объявляет — __block bool bOK = true;
293 Если (GAllowApplePlatformSymbolication)
295   Объявляет — CSSymbolicatorRef Symbolicator = Database.AppleDB;
296   Если ( !CSIsNull(Symbolicator) )
298     Объявляет — __block TMap<FString, int32> StringLookup;
300     Объявляет — CSSymbolOwnerRef SymbolOwner = CSSymbolicatorGetSymbolOwner(Symbolicator);
301     Объявляет — CFUUIDRef OwnerUUID = CSSymbolOwnerGetUUID(SymbolOwner);
302     Объявляет — const char* OwnerName = CSSymbolOwnerGetName(SymbolOwner);
303     Объявляет — vm_address_t BaseAddress = CSSymbolOwnerGetBaseAddress(SymbolOwner);
305     Записывает в Database.GenericDB->Name значение OwnerName
306     Вызывает Database.GenericDB->StringTable.Reset()
307     Вызывает Database.GenericDB->Symbols.Reset()
309     Если (BinarySignature.Len())
311       Объявляет — CFUUIDRef UUID = CFUUIDCreateFromString(kCFAllocatorDefault, (CFStringRef)BinarySignature.GetNSString());
312       Вызывает check(UUID)
313       Записывает в Database.GenericDB->Signature значение BinarySignature
315     Иначе
317       Объявляет — CFStringRef String = CFUUIDCreateString(kCFAllocatorDefault, OwnerUUID);
318       Вызывает check(String)
319       Записывает в Database.GenericDB->Signature значение FString((NSString*)String)
320       Вызывает CFRelease(String)
323     Вызывает CSSymbolicatorForeachSymbolAtTime(Symbolicator, kCSNow, ^(CSSymbolRef Symbol){ CSSymbolOwnerRef Owner = CSSymbolGetSymbolOwner(Symbol); if (CSEqual(SymbolOwner, Owner)) { __block FGenericPlatformSymbolData SymbolData; CSRange Range = CSSymbolGetRange(Symbol); const char* Name = CSSymbolGetName(Symbol); SymbolData.Start = Range.Location - BaseAddress; SymbolData.Length = Range.Length; int32* NameIndex = StringLookup.Find(Name); if(NameIndex) { SymbolData.NameIdx = *NameIndex; } else { SymbolData.NameIdx = Database.GenericDB->StringTable.Num(); StringLookup.Add(Name, SymbolData.NameIdx); Database.GenericDB->StringTable.Push(Name); } CSSymbolForeachSourceInfo(Symbol, ^(CSSourceInfoRef SourceInfo){ int Line = CSSourceInfoGetLineNumber(SourceInfo); const char* Path = CSSourceInfoGetPath(SourceInfo); CSRange InfoRange = CSSourceInfoGetRange(SourceInfo); FGenericPlatformSymbolInfo Info; Info.Line = Line; Info.Start = InfoRange.Location - BaseAddress; Info.Length = InfoRange.Length; int32* PathIndex = StringLookup.Find(Path); if(PathIndex) { Info.PathIdx = *PathIndex; } else { Info.PathIdx = Database.GenericDB->StringTable.Num(); StringLookup.Add(Path, Info.PathIdx); Database.GenericDB->StringTable.Push(Path); } SymbolData.SymbolInfo.Add(Info); return 0; }); Database.GenericDB->Symbols.Add(SymbolData); } else { UE_LOGF(LogInit, Warning, "FApplePlatformSymbolication::SaveSymbolDatabaseForBinary doesn't handle Mach-O binaries/.dSYMs with multiple symbol owners!")
376     Записывает в bOK значение false
377     Возвращает 1
379   Возвращает 0
380 Фрагмент с неоднозначным синтаксисом — )
380 Операция — ;
381 Обновляет bOK операцией &= с (Database.GenericDB->Symbols.Num() >= 1)
```

<a id="sym-1188280"></a>

## FApplePlatformSymbolication::SymbolInfoForStrippedSymbol

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 393 · function

```
bool FApplePlatformSymbolication::SymbolInfoForStrippedSymbol(FApplePlatformSymbolDatabase const & Database,uint64 ProgramCounter,uint64 ModuleOffset,FString ModuleSignature,FProgramCounterSymbolInfo & Info)
```

AST · строки 393–444

```
395 Объявляет — bool bOK = FGenericPlatformSymbolication::SymbolInfoForStrippedSymbol(*Database.GenericDB, ProgramCounter, ModuleOffset, ModuleSignature, Info);
396 Если (!bOK && GAllowApplePlatformSymbolication && !CSIsNull(Database.AppleDB) && (ModuleSignature.Len()))
398   Объявляет — CSSymbolicatorRef Symbolicator = Database.AppleDB;
400   Объявляет — CFUUIDRef UUID = CFUUIDCreateFromString(kCFAllocatorDefault, (CFStringRef)ModuleSignature.GetNSString());
401   Вызывает check(UUID)
403   Объявляет — CSSymbolOwnerRef SymbolOwner = CSSymbolicatorGetSymbolOwnerWithUUIDAtTime(Symbolicator, UUID, kCSNow);
404   Если (!CSIsNull(SymbolOwner))
406     Объявляет — ANSICHAR const* DylibName = CSSymbolOwnerGetName(SymbolOwner);
407     Вызывает FCStringAnsi::Strcpy(Info.ModuleName, DylibName)
409     Объявляет — uint64 Address = ProgramCounter >= ModuleOffset ? (ProgramCounter - ModuleOffset) : ProgramCounter;
411     Объявляет — vm_address_t BaseAddress = CSSymbolOwnerGetBaseAddress(SymbolOwner);
412     Объявляет — CSSymbolRef Symbol = CSSymbolicatorGetSymbolWithAddressAtTime(Symbolicator, ((vm_address_t)Address) + BaseAddress, kCSNow);
413     Если (!CSIsNull(Symbol))
415       Объявляет — ANSICHAR const* FunctionName = CSSymbolGetName(Symbol);
416       Если (FunctionName)
418         Вызывает FCStringAnsi::Strncpy(Info.FunctionName, FunctionName, UE_ARRAY_COUNT(Info.FunctionName))
421       Объявляет — CSRange Range = CSSymbolGetRange(Symbol);
422       Записывает в Info.SymbolDisplacement значение (ProgramCounter - Range.Location)
423       Записывает в Info.OffsetInModule значение Range.Location
424       Записывает в Info.ProgramCounter значение ProgramCounter
426       Объявляет — CSSourceInfoRef SymbolInfo = CSSymbolicatorGetSourceInfoWithAddressAtTime(Symbolicator, ((vm_address_t)Address) + BaseAddress, kCSNow);
427       Если (!CSIsNull(SymbolInfo))
429         Записывает в Info.LineNumber значение CSSourceInfoGetLineNumber(SymbolInfo)
431         Объявляет — ANSICHAR const* FileName = CSSourceInfoGetPath(SymbolInfo);
432         Если (FileName)
434           Вызывает FCStringAnsi::Strncpy(Info.Filename, FileName, UE_ARRAY_COUNT(Info.FunctionName))
438       Записывает в bOK значение true
443 Возвращает bOK
```

<a id="sym-1188281"></a>

## FApplePlatformSymbolication::SymbolInfoForAddress

Source/Runtime/Core/Private/Apple/ApplePlatformSymbolication.cpp, строка 446 · function

```
bool FApplePlatformSymbolication::SymbolInfoForAddress(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

AST · строки 446–483

```
448 Объявляет — bool bOK = false;
451 Записывает в out_SymbolInfo.ProgramCounter значение ProgramCounter
453 Если (GAllowApplePlatformSymbolication)
455   Объявляет — CSSymbolicatorRef Symbolicator = CSSymbolicatorCreateWithPid(FPlatformProcess::GetCurrentProcessId());
456   Если (!CSIsNull(Symbolicator))
458     Объявляет — CSSourceInfoRef Symbol = CSSymbolicatorGetSourceInfoWithAddressAtTime(Symbolicator, (vm_address_t)ProgramCounter, kCSNow);
460     Если (!CSIsNull(Symbol))
462       Записывает в out_SymbolInfo.LineNumber значение CSSourceInfoGetLineNumber(Symbol)
463       Вызывает FGenericPlatformStackWalk::CopyVirtualPathToLocal(out_SymbolInfo.Filename, UE_ARRAY_COUNT(out_SymbolInfo.Filename), CSSourceInfoGetPath(Symbol))
464       Вызывает FCStringAnsi::Strncpy(out_SymbolInfo.FunctionName, CSSymbolGetName(CSSourceInfoGetSymbol(Symbol)), UE_ARRAY_COUNT(out_SymbolInfo.FunctionName))
465       Объявляет — CSRange CodeRange = CSSourceInfoGetRange(Symbol);
466       Записывает в out_SymbolInfo.SymbolDisplacement значение (ProgramCounter - CodeRange.Location)
468       Объявляет — CSSymbolOwnerRef Owner = CSSourceInfoGetSymbolOwner(Symbol);
469       Если (!CSIsNull(Owner))
471         Объявляет — ANSICHAR const* DylibName = CSSymbolOwnerGetName(Owner);
472         Вызывает FCStringAnsi::Strncpy(out_SymbolInfo.ModuleName, DylibName, UE_ARRAY_COUNT(out_SymbolInfo.ModuleName))
474         Записывает в bOK значение out_SymbolInfo.LineNumber != 0
478     Вызывает CSRelease(Symbolicator)
482 Возвращает bOK
```

<a id="sym-1188282"></a>

## FApplePlatformTLS::GetCurrentThreadId

Source/Runtime/Core/Private/Apple/ApplePlatformTLS.cpp, строка 11 · function

```
uint32 FApplePlatformTLS::GetCurrentThreadId()
```

AST · строки 11–14

```
13 Возвращает (uint32)pthread_mach_thread_np(pthread_self())
```

<a id="sym-1188283"></a>

## FApplePlatformTLS::AllocTlsSlot

Source/Runtime/Core/Private/Apple/ApplePlatformTLS.cpp, строка 16 · function

```
uint32 FApplePlatformTLS::AllocTlsSlot()
```

AST · строки 16–25

```
19 Объявляет — pthread_key_t SlotKey = 0;
20 Если (pthread_key_create(&SlotKey, NULL) != 0)
22   Записывает в SlotKey значение InvalidTlsSlot
24 Возвращает SlotKey
```

<a id="sym-1188284"></a>

## FApplePlatformTLS::SetTlsValue

Source/Runtime/Core/Private/Apple/ApplePlatformTLS.cpp, строка 27 · function

```
void FApplePlatformTLS::SetTlsValue(uint32 SlotIndex,void * Value)
```

AST · строки 27–30

```
29 Вызывает pthread_setspecific((pthread_key_t)SlotIndex, Value)
```

<a id="sym-1188285"></a>

## FApplePlatformTLS::GetTlsValue

Source/Runtime/Core/Private/Apple/ApplePlatformTLS.cpp, строка 32 · function

```
void * FApplePlatformTLS::GetTlsValue(uint32 SlotIndex)
```

AST · строки 32–35

```
34 Возвращает pthread_getspecific((pthread_key_t)SlotIndex)
```

<a id="sym-1188286"></a>

## FApplePlatformTLS::FreeTlsSlot

Source/Runtime/Core/Private/Apple/ApplePlatformTLS.cpp, строка 37 · function

```
void FApplePlatformTLS::FreeTlsSlot(uint32 SlotIndex)
```

AST · строки 37–40

```
39 Вызывает pthread_key_delete((pthread_key_t)SlotIndex)
```

<a id="sym-1188287"></a>

## __anonb96b2ab20111::TimeValToSecond

Source/Runtime/Core/Private/Apple/ApplePlatformTime.cpp, строка 23 · function

```
double __anonb96b2ab20111::TimeValToSecond(timeval & tv)
```

AST · строки 23–26

```
25 Возвращает static_cast<double>(tv.tv_sec) + static_cast<double>(tv.tv_usec) / 1e6
```

<a id="sym-1188288"></a>

## FApplePlatformTime::InitTiming

Source/Runtime/Core/Private/Apple/ApplePlatformTime.cpp, строка 29 · function

```
double FApplePlatformTime::InitTiming(void)
```

AST · строки 29–37

```
32 Объявляет — mach_timebase_info_data_t Info;
33 Вызывает verify( mach_timebase_info( &Info ) == 0 )
34 Записывает в SecondsPerCycle значение 1e-9 * (double)Info.numer / (double)Info.denom
35 Записывает в SecondsPerCycle64 значение 1e-9 * (double)Info.numer / (double)Info.denom
36 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1188289"></a>

## FApplePlatformTime::Seconds

Source/Runtime/Core/Private/Apple/ApplePlatformTime.cpp, строка 39 · function

```
double FApplePlatformTime::Seconds()
```

AST · строки 39–44

```
41 Объявляет — uint64 Cycles = mach_absolute_time();
43 Возвращает static_cast<double>(Cycles) * GetSecondsPerCycle() + GetSecondsTimeOffset()
```

<a id="sym-1188290"></a>

## FApplePlatformTime::Cycles

Source/Runtime/Core/Private/Apple/ApplePlatformTime.cpp, строка 46 · function

```
uint32 FApplePlatformTime::Cycles()
```

AST · строки 46–50

```
48 Объявляет — uint64 Cycles = mach_absolute_time();
49 Возвращает Cycles
```

<a id="sym-1188291"></a>

## FApplePlatformTime::Cycles64

Source/Runtime/Core/Private/Apple/ApplePlatformTime.cpp, строка 52 · function

```
uint64 FApplePlatformTime::Cycles64()
```

AST · строки 52–56

```
54 Объявляет — uint64 Cycles = mach_absolute_time();
55 Возвращает Cycles
```

<a id="sym-1188292"></a>

## FApplePlatformTime::GetCPUTime

Source/Runtime/Core/Private/Apple/ApplePlatformTime.cpp, строка 58 · function

```
FCPUTime FApplePlatformTime::GetCPUTime()
```

AST · строки 58–98

```
61 Объявляет — const double MinDelayBetweenChecks = 0.025;
64 Объявляет — static double PreviousUpdateTime = GStartTime;
66 Объявляет — static double PreviousSystemAndUserProcessTime = 0.0;
69 Объявляет — static float CurrentCpuUtilization = 0.0f;
71 Объявляет — static float CurrentCpuUtilizationNormalized = 0.0f;
73 Объявляет — const double CurrentTime = Seconds();
76 Объявляет — double TimeSinceLastUpdate = CurrentTime - PreviousUpdateTime ;
77 Если (TimeSinceLastUpdate >= MinDelayBetweenChecks)
79   Объявляет — struct rusage Usage;
80   Если (0 == getrusage(RUSAGE_SELF, &Usage))
82     Объявляет — const double CurrentSystemAndUserProcessTime = TimeValToSecond(Usage.ru_utime) + TimeValToSecond(Usage.ru_stime);
83     Объявляет — const double CpuTimeDuringPeriod = CurrentSystemAndUserProcessTime - PreviousSystemAndUserProcessTime;
85     Объявляет — double CurrentCpuUtilizationHighPrec = CpuTimeDuringPeriod / TimeSinceLastUpdate * 100.0;
88     Записывает в CurrentCpuUtilizationNormalized значение static_cast< float >( CurrentCpuUtilizationHighPrec / static_cast< double >( FPlatformMisc::NumberOfCoresIncludingHyperthreads() ) )
89     Записывает в CurrentCpuUtilization значение static_cast< float >( CurrentCpuUtilizationHighPrec )
92     Записывает в PreviousSystemAndUserProcessTime значение CurrentSystemAndUserProcessTime
93     Записывает в PreviousUpdateTime значение CurrentTime
97 Возвращает FCPUTime(CurrentCpuUtilizationNormalized, CurrentCpuUtilization)
```

<a id="sym-1188293"></a>

## UE::Private::LockRuntimeDispatch

Source/Runtime/Core/Private/Apple/AppleRecursiveMutex.cpp, строка 13 · function

```
void UE::Private::LockRuntimeDispatch(os_unfair_lock_t lock,os_unfair_lock_flags_t flags)
```

AST · строки 13–24

```
22 Записывает в LockWithFlags значение os_unfair_lock_lock_with_flags ? os_unfair_lock_lock_with_flags : &LockFallback
23 Вызывает LockWithFlags(lock, flags)
```

<a id="sym-1188294"></a>

## UE::Private::LockFallback

Source/Runtime/Core/Private/Apple/AppleRecursiveMutex.cpp, строка 26 · function

```
void UE::Private::LockFallback(os_unfair_lock_t lock,os_unfair_lock_flags_t flags)
```

AST · строки 26–30

```
28 Операция — (void)flags
29 Вызывает os_unfair_lock_lock(lock)
```

<a id="sym-1188295"></a>

## FAppleStringUtils::ConvertToNSString

Source/Runtime/Core/Private/Apple/AppleStringUtils.cpp, строка 25 · function

```
@end NSString * FAppleStringUtils::ConvertToNSString(const FString & InString)
```

AST с фрагментами · строки 25–31

```
27 Объявляет — NSString* OutString = (NSString*)(InString.GetCFString());
28 Фрагмент с неоднозначным синтаксисом — [OutString autorelease]
28 Операция — ;
30 Возвращает OutString
```

<a id="sym-1188296"></a>

## FAppleStringUtils::ConvertToFString

Source/Runtime/Core/Private/Apple/AppleStringUtils.cpp, строка 33 · function

```
FString FAppleStringUtils::ConvertToFString(const NSString * InNSString)
```

AST с фрагментами · строки 33–36

```
35 Возвращает FString((__bridge CFStringRef)InNSString)
```

<a id="sym-1188297"></a>

## FAsyncGraphTask::FAsyncGraphTask

Source/Runtime/Core/Private/Async/Async.cpp, строка 18 · function

```
FAsyncGraphTask::FAsyncGraphTask(ENamedThreads::Type InDesiredThread,TUniqueFunction<void ()> && InFunction)
```

AST · строки 18–21

```
19 Инициализирует — : DesiredThread(InDesiredThread) , Function(MoveTemp(InFunction))
21 Пустое тело функции.
```

<a id="sym-1188298"></a>

## FAsyncGraphTask::DoTask

Source/Runtime/Core/Private/Async/Async.cpp, строка 24 · function

```
void FAsyncGraphTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление Function без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Function()
```

<a id="sym-1188299"></a>

## FAsyncGraphTask::GetDesiredThread

Source/Runtime/Core/Private/Async/Async.cpp, строка 30 · function

```
ENamedThreads::Type FAsyncGraphTask::GetDesiredThread()
```

AST · строки 30–33

```
32 Возвращает DesiredThread
```

<a id="sym-1188300"></a>

## FAsyncThreadIndex::GetNext

Source/Runtime/Core/Private/Async/Async.cpp, строка 48 · function

```
int32 FAsyncThreadIndex::GetNext()
```

AST · строки 48–52

```
50 Объявляет — static FThreadSafeCounter ThreadIndex;
51 Возвращает ThreadIndex.Add(1)
```

<a id="sym-1188301"></a>

## AsyncTask

Source/Runtime/Core/Private/Async/Async.cpp, строка 54 · function

```
void AsyncTask(ENamedThreads::Type Thread,TUniqueFunction<void ()> Function)
```

AST · строки 54–57

```
56 Вызывает TGraphTask<FAsyncGraphTask>::CreateTask().ConstructAndDispatchWhenReady(Thread, MoveTemp(Function))
```

<a id="sym-1188302"></a>

## UE::Private::CheckRefCountIsNonZero

Source/Runtime/Core/Private/Async/AtomicRefCount.cpp, строка 6 · function

```
void UE::Private::CheckRefCountIsNonZero()
```

Границы Ctags · строки 6–9

```
8 Вызывает check(!"Release() was called on an object which is already at a zero refcount.")
```

<a id="sym-1188303"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 22 · prototype

```
CSV_DEFINE_CATEGORY(Scheduler,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1188304"></a>

## LowLevelTasks::DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 26 · prototype

```
LowLevelTasks::DEFINE_LOG_CATEGORY(LowLevelTasks)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1188305"></a>

## LowLevelTasks::FTlsValuesAllocator::Malloc

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 37 · function

```
void * LowLevelTasks::FTlsValuesAllocator::Malloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Возвращает результат AnsiMallocUntracked с аргументами Count, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–45

```
44 Возвращает AnsiMallocUntracked(Count, Alignment)
```

<a id="sym-1188306"></a>

## LowLevelTasks::FTlsValuesAllocator::Free

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 47 · function

```
void LowLevelTasks::FTlsValuesAllocator::Free(void * Ptr)
```

Передаёт управление AnsiFreeUntracked с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает AnsiFreeUntracked(Ptr)
```

<a id="sym-1188307"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::operator new

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 53 · function

```
void * LowLevelTasks::FSchedulerTls::FTlsValues::operator new(size_t Size)
```

Возвращает результат FTlsValuesAllocator::Malloc с аргументами Size, PLATFORM_CACHE_LINE_SIZE. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–56

```
55 Возвращает FTlsValuesAllocator::Malloc(Size, PLATFORM_CACHE_LINE_SIZE)
```

<a id="sym-1188308"></a>

## LowLevelTasks::FSchedulerTls::FTlsValues::operator delete

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 58 · function

```
void LowLevelTasks::FSchedulerTls::FTlsValues::operator delete(void * Ptr)
```

Передаёт управление FTlsValuesAllocator::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 58–61

```
60 Вызывает FTlsValuesAllocator::Free(Ptr)
```

<a id="sym-1188309"></a>

## LowLevelTasks::FSchedulerTls::FImpl::ProcessPendingTlsValuesNoLock

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 72 · function

```
void LowLevelTasks::FSchedulerTls::FImpl::ProcessPendingTlsValuesNoLock()
```

AST · строки 72–88

```
74 Вызывает PendingInsertTlsValues.ConsumeAllLifo( [](FTlsValues* TlsValues) { TlsValues->LinkHead(ThreadTlsValues); } )
81 Вызывает PendingDeleteTlsValues.ConsumeAllLifo( [](FTlsValues* TlsValues) { TlsValues->Unlink(); delete TlsValues; } )
```

<a id="sym-1188310"></a>

## LowLevelTasks::FSchedulerTls::FImpl::ProcessPendingTlsValuesNoLock::__anon399447550202

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 76 · function

```
LowLevelTasks::FSchedulerTls::FImpl::ProcessPendingTlsValuesNoLock::__anon399447550202(FTlsValues* TlsValues)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Вызывает TlsValues->LinkHead(ThreadTlsValues)
```

<a id="sym-1188311"></a>

## LowLevelTasks::FSchedulerTls::FImpl::ProcessPendingTlsValuesNoLock::__anon399447550302

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 83 · function

```
LowLevelTasks::FSchedulerTls::FImpl::ProcessPendingTlsValuesNoLock::__anon399447550302(FTlsValues* TlsValues)
```

Лямбда AST · строки 83–86

```
82 Захват лямбды — []
84 Вызывает TlsValues->Unlink()
85 Операция — delete TlsValues
```

<a id="sym-1188312"></a>

## LowLevelTasks::FSchedulerTls::FTlsValuesHolder::FTlsValuesHolder

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 97 · function

```
LowLevelTasks::FSchedulerTls::FTlsValuesHolder::FTlsValuesHolder()
```

Границы Ctags · строки 97–115

```
100 Если (!FPlatformMallocCrash::IsActive())
102   Записывает в TlsValues значение new FTlsValues()
104   Если (FImpl::ThreadTlsValuesMutex.TryLock())
106     Вызывает FImpl::ProcessPendingTlsValuesNoLock()
107     Вызывает TlsValues->LinkHead(FImpl::ThreadTlsValues)
108     Вызывает FImpl::ThreadTlsValuesMutex.Unlock()
110   Иначе
112     Вызывает FImpl::PendingInsertTlsValues.ProduceItem(TlsValues)
```

<a id="sym-1188313"></a>

## LowLevelTasks::FSchedulerTls::FTlsValuesHolder::~FTlsValuesHolder

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 117 · function

```
LowLevelTasks::FSchedulerTls::FTlsValuesHolder::~FTlsValuesHolder()
```

Границы Ctags · строки 117–135

```
119 Если (TlsValues && !FPlatformMallocCrash::IsActive())
121   Если (FImpl::ThreadTlsValuesMutex.TryLock())
123     Вызывает FImpl::ProcessPendingTlsValuesNoLock()
124     Вызывает TlsValues->Unlink()
125     Вызывает FImpl::ThreadTlsValuesMutex.Unlock()
126     Операция — delete TlsValues
128   Иначе
130     Вызывает FImpl::PendingDeleteTlsValues.ProduceItem(TlsValues)
133   Записывает в TlsValues значение nullptr
```

<a id="sym-1188314"></a>

## LowLevelTasks::Private::FOversubscriptionTls::GetIsOversubscriptionAllowedRef

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 137 · function

```
FORCENOINLINE bool & LowLevelTasks::Private::FOversubscriptionTls::GetIsOversubscriptionAllowedRef()
```

Границы Ctags · строки 137–140

```
139 Возвращает bIsOversubscriptionAllowed
```

<a id="sym-1188315"></a>

## LowLevelTasks::FOversubscriptionScope::TryIncrementOversubscription

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 142 · function

```
FORCENOINLINE void LowLevelTasks::FOversubscriptionScope::TryIncrementOversubscription()
```

AST · строки 142–158

```
144 Если (Private::FOversubscriptionTls::IsOversubscriptionAllowed())
146   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
147     Если (CpuChannel)
149       Объявляет — static uint32 OversubscriptionTraceId = FCpuProfilerTrace::OutputEventType("Oversubscription");
150       Вызывает FCpuProfilerTrace::OutputBeginEvent(OversubscriptionTraceId)
151       Записывает в bCpuBeginEventEmitted значение true
155   Записывает в bIncrementOversubscriptionEmitted значение true
156   Вызывает FScheduler::Get().IncrementOversubscription()
```

<a id="sym-1188316"></a>

## LowLevelTasks::FOversubscriptionScope::DecrementOversubscription

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 160 · function

```
FORCENOINLINE void LowLevelTasks::FOversubscriptionScope::DecrementOversubscription()
```

AST · строки 160–172

```
162 Вызывает FScheduler::Get().DecrementOversubscription()
163 Записывает в bIncrementOversubscriptionEmitted значение false
165 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
166   Если (bCpuBeginEventEmitted)
168     Вызывает FCpuProfilerTrace::OutputEndEvent()
169     Записывает в bCpuBeginEventEmitted значение false
```

<a id="sym-1188317"></a>

## LowLevelTasks::FSchedulerTls::GetTlsValuesRef

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 174 · function

```
FORCENOINLINE FSchedulerTls::FTlsValues & LowLevelTasks::FSchedulerTls::GetTlsValuesRef()
```

Границы Ctags · строки 174–177

```
176 Возвращает *TlsValuesHolder.TlsValues
```

<a id="sym-1188318"></a>

## LowLevelTasks::FScheduler::CreateWorker

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 181 · function

```
TUniquePtr<FThread> LowLevelTasks::FScheduler::CreateWorker(uint32 WorkerId,const TCHAR * Name,bool bPermitBackgroundWork,FThread::EForkable IsForkable,Private::FWaitEvent * ExternalWorkerEvent,FSchedulerTls::FLocalQueueType * ExternalWorkerLocalQueue,EThreadPriority Priority,uint64 InAffinity,uint32 StackSize)
```

AST · строки 181–226

```
183 Объявляет — const uint32 WaitTimes[8] = { 719, 991, 1361, 1237, 1597, 953, 587, 1439 };
184 Объявляет — uint32 WaitTime = WaitTimes[WorkerId % 8];
185 Объявляет — uint64 ThreadAffinityMask = FPlatformAffinity::GetTaskGraphThreadMask();
186 Если (bPermitBackgroundWork && FPlatformAffinity::GetTaskGraphBackgroundTaskMask() != 0xFFFFFFFFFFFFFFFF)
188   Записывает в ThreadAffinityMask значение FPlatformAffinity::GetTaskGraphBackgroundTaskMask()
190 Если (InAffinity)
193   Записывает в ThreadAffinityMask значение InAffinity
196 Объявляет — const FProcessorGroupDesc& ProcessorGroups = FPlatformMisc::GetProcessorGroupDesc();
197 Объявляет — int32 CpuGroupCount = ProcessorGroups.NumProcessorGroups;
198 Объявляет — uint16 CpuGroup = 0;
201 Объявляет — uint64 GroupWorkerId = WorkerId + 2;
202 Цикл — for (uint16 GroupIndex = 0; GroupIndex < CpuGroupCount; GroupIndex++)
204   Записывает в CpuGroup значение GroupIndex
206   Объявляет — uint32 CpusInGroup = FMath::CountBits64(ProcessorGroups.ThreadAffinities[GroupIndex]);
207   Если (GroupWorkerId < CpusInGroup)
209     Если (CpuGroup != 0)
211       Записывает в ThreadAffinityMask значение MAX_uint64
213     Выходит из ближайшего цикла или switch — break;
215   Обновляет GroupWorkerId операцией -= с CpusInGroup
218 Возвращает MakeUnique<FThread> ( Name, [this, ExternalWorkerEvent, ExternalWorkerLocalQueue, WaitTime, bPermitBackgroundWork] { WorkerMain(ExternalWorkerEvent, ExternalWorkerLocalQueue, WaitTime, bPermitBackgroundWork); }, StackSize, Priority, FThreadAffinity{ ThreadAffinityMask & ProcessorGroups.ThreadAffinities[CpuGroup], CpuGroup }, IsForkable )
```

<a id="sym-1188319"></a>

## LowLevelTasks::FScheduler::CreateWorker::__anon399447550402

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 222 · function

```
LowLevelTasks::FScheduler::CreateWorker::__anon399447550402
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this, ExternalWorkerEvent, ExternalWorkerLocalQueue, WaitTime, bPermitBackgroundWork]
223 Вызывает WorkerMain(ExternalWorkerEvent, ExternalWorkerLocalQueue, WaitTime, bPermitBackgroundWork)
```

<a id="sym-1188320"></a>

## LowLevelTasks::FScheduler::StartWorkers

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 228 · function

```
void LowLevelTasks::FScheduler::StartWorkers(uint32 NumForegroundWorkers,uint32 NumBackgroundWorkers,FThread::EForkable IsForkable,EThreadPriority InWorkerPriority,EThreadPriority InBackgroundPriority,uint64 InWorkerAffinity,uint64 InBackgroundAffinity,uint32 InWorkersStackSize)
```

AST · строки 228–369

```
231 Вызывает check(IsInGameThread())
232 Объявляет — int32 Value = 0;
233 Если (FParse::Value(FCommandLine::Get(), TEXT("TaskGraphUseDynamicPrioritization="), Value))
235   Записывает в GTaskGraphUseDynamicPrioritization значение Value != 0
238 Если (FParse::Value(FCommandLine::Get(), TEXT("TaskGraphUseDynamicThreadCreation="), Value))
240   Записывает в GTaskGraphUseDynamicThreadCreation значение Value != 0
243 Если (NumForegroundWorkers == 0 && NumBackgroundWorkers == 0)
245   Записывает в NumForegroundWorkers значение FMath::Max<int32>(1, FMath::Min<int32>(2, FPlatformMisc::NumberOfWorkerThreadsToSpawn() - 1))
246   Записывает в NumBackgroundWorkers значение FMath::Max<int32>(1, FPlatformMisc::NumberOfWorkerThreadsToSpawn() - NumForegroundWorkers)
249 Записывает в WorkerPriority значение InWorkerPriority
250 Записывает в BackgroundPriority значение InBackgroundPriority
252 Если (InWorkerAffinity)
254   Записывает в WorkerAffinity значение InWorkerAffinity
256 Если (InBackgroundAffinity)
258   Записывает в BackgroundAffinity значение InBackgroundAffinity
261 Записывает в WorkerStackSize значение InWorkersStackSize
263 Объявляет — const bool bSupportsMultithreading = FPlatformProcess::SupportsMultithreading() || FForkProcessHelper::IsForkedMultithreadInstance();
265 Объявляет — uint32 OldActiveWorkers = ActiveWorkers.load(std::memory_order_relaxed);
266 Если (OldActiveWorkers == 0 && bSupportsMultithreading && ActiveWorkers.compare_exchange_strong(OldActiveWorkers, NumForegroundWorkers + NumBackgroundWorkers, std::memory_order_relaxed))
268   Объявляет — UE::TUniqueLock Lock(WorkerThreadsCS);
269   Вызывает check(!WorkerThreads)
270   Вызывает check(!WorkerLocalQueues.Num())
271   Вызывает check(!WorkerEvents.Num())
272   Вызывает check(NextWorkerId == 0)
273   Записывает в ForegroundCreationIndex значение 0
274   Записывает в BackgroundCreationIndex значение 0
276   Объявляет — const float OversubscriptionRatio = FMath::Max(1.0f, GTaskGraphOversubscriptionRatio);
277   Объявляет — const int32 MaxForegroundWorkers = FMath::CeilToInt(float(NumForegroundWorkers) * OversubscriptionRatio);
278   Объявляет — const int32 MaxBackgroundWorkers = FMath::CeilToInt(float(NumBackgroundWorkers) * OversubscriptionRatio);
279   Объявляет — const int32 MaxWorkers = MaxForegroundWorkers + MaxBackgroundWorkers;
280   Объявляет — const EThreadPriority ActualBackgroundPriority = GTaskGraphUseDynamicPrioritization ? WorkerPriority : BackgroundPriority;
282   Если (GameThreadLocalQueue == nullptr)
284     Записывает в GameThreadLocalQueue значение MakeUnique<FSchedulerTls::FLocalQueueType>(QueueRegistry, Private::ELocalQueueType::EForeground)
286   Записывает в FSchedulerTls::GetTlsValuesRef().LocalQueue значение GameThreadLocalQueue.Get()
288   Вызывает WorkerEvents.SetNum(MaxWorkers)
289   Вызывает WorkerLocalQueues.SetNum(MaxWorkers)
290   Вызывает WorkerThreads.Reset(new std::atomic<FThread*>[MaxWorkers])
292   Объявляет — auto CreateThread = [this, IsForkable](Private::ELocalQueueType LocalQueueType, const TCHAR* ThreadGroup, const TCHAR* Prefix, std::atomic<int32>& CreationIndex, int32 NumWorkers, int32 NumMaxWorkers, EThreadPriority Priority, uint64 Affinity, uint32 StackSize) { TRACE_CPUPROFILER_EVENT_SCOPE(CreateWorkerThread); LLM_SCOPE_BYNAME(TEXT("EngineMisc/WorkerThreads")); // Thread creation can end up waiting, we don't want to recursively oversubscribe if that happens. Private::FOversubscriptionAllowedScope _(false); const int32 LocalCreationIndex = CreationIndex++; check(LocalCreationIndex < NumMaxWorkers); const bool bIsStandbyWorker = LocalCreationIndex >= NumWorkers; FString WorkerName; if (bIsStandbyWorker) { WorkerName = FString::Printf(TEXT("%s Worker (Standby #%d)"), Prefix, LocalCreationIndex - NumWorkers); } else { WorkerName = FString::Printf(TEXT("%s Worker #%d"), Prefix, LocalCreationIndex); } uint32 WorkerId = NextWorkerId++; UE::Trace::ThreadGroupBegin(ThreadGroup); WorkerLocalQueues[WorkerId].Init(QueueRegistry, LocalQueueType); WorkerEvents[WorkerId].bIsStandby = bIsStandbyWorker; WorkerThreads[WorkerId] = CreateWorker( WorkerId, *WorkerName, LocalQueueType == Private::ELocalQueueType::EBackground, /* bPermitBackgroundWork */ IsForkable, &WorkerEvents[WorkerId], &WorkerLocalQueues[WorkerId], Priority, Affinity, StackSize).Release(); UE::Trace::ThreadGroupEnd(); };
333   Объявляет — TFunction<void()> ForegroundCreateThread = [this, CreateThread, NumWorkers = NumForegroundWorkers, MaxWorkers = MaxForegroundWorkers]() { CreateThread(Private::ELocalQueueType::EForeground, TEXT("Foreground Workers"), TEXT("Foreground"), ForegroundCreationIndex, NumWorkers, MaxWorkers, WorkerPriority, WorkerAffinity, WorkerStackSize); };
339   Объявляет — TFunction<void()> BackgroundCreateThread = [this, CreateThread, NumWorkers = NumBackgroundWorkers, MaxWorkers = MaxBackgroundWorkers, ActualBackgroundPriority]() { CreateThread(Private::ELocalQueueType::EBackground, TEXT("Background Workers"), TEXT("Background"), BackgroundCreationIndex, NumWorkers, MaxWorkers, ActualBackgroundPriority, BackgroundAffinity, WorkerStackSize); };
345   Вызывает WaitingQueue[0].Init(NumForegroundWorkers, MaxForegroundWorkers, ForegroundCreateThread, GTaskGraphUseDynamicThreadCreation ? 0 : MaxForegroundWorkers /* ActiveThreadCount */)
346   Вызывает WaitingQueue[1].Init(NumBackgroundWorkers, MaxBackgroundWorkers, BackgroundCreateThread, GTaskGraphUseDynamicThreadCreation ? 0 : MaxBackgroundWorkers /* ActiveThreadCount */)
349   Если (!GTaskGraphUseDynamicThreadCreation)
351     Цикл — for (int32 Index = 0; Index < MaxForegroundWorkers; Index++)
353       Вызывает ForegroundCreateThread()
356     Цикл — for (int32 Index = 0; Index < MaxBackgroundWorkers; Index++)
358       Вызывает BackgroundCreateThread()
361   Иначе
361     Если (TemporaryShutdown)
365       Вызывает WaitingQueue[0].Notify()
366       Вызывает WaitingQueue[1].Notify()
```

<a id="sym-1188321"></a>

## LowLevelTasks::FScheduler::StartWorkers::__anon399447550502

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 294 · function

```
LowLevelTasks::FScheduler::StartWorkers::__anon399447550502(Private::ELocalQueueType LocalQueueType, const TCHAR* ThreadGroup, const TCHAR* Prefix, std::atomic<int32>& CreationIndex, int32 NumWorkers, int32 NumMaxWorkers, EThreadPriority Priority, uint64 Affinity, uint32 StackSize)
```

Лямбда AST · строки 294–331

```
293 Захват лямбды — [this, IsForkable]
295 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateWorkerThread)
296 Вызывает LLM_SCOPE_BYNAME(TEXT("EngineMisc/WorkerThreads"))
299 Объявляет — Private::FOversubscriptionAllowedScope _(false);
301 Объявляет — const int32 LocalCreationIndex = CreationIndex++;
302 Вызывает check(LocalCreationIndex < NumMaxWorkers)
303 Объявляет — const bool bIsStandbyWorker = LocalCreationIndex >= NumWorkers;
304 Объявляет — FString WorkerName;
305 Если (bIsStandbyWorker)
307   Записывает в WorkerName значение FString::Printf(TEXT("%s Worker (Standby #%d)"), Prefix, LocalCreationIndex - NumWorkers)
309 Иначе
311   Записывает в WorkerName значение FString::Printf(TEXT("%s Worker #%d"), Prefix, LocalCreationIndex)
314 Объявляет — uint32 WorkerId = NextWorkerId++;
315 Вызывает UE::Trace::ThreadGroupBegin(ThreadGroup)
316 Вызывает WorkerLocalQueues[WorkerId].Init(QueueRegistry, LocalQueueType)
317 Записывает в WorkerEvents[WorkerId].bIsStandby значение bIsStandbyWorker
318 Записывает в WorkerThreads[WorkerId] значение CreateWorker( WorkerId, *WorkerName, LocalQueueType == Private::ELocalQueueType::EBackground, /* bPermitBackgroundWork */ IsForkable, &WorkerEvents[WorkerId], &WorkerLocalQueues[WorkerId], Priority, Affinity, StackSize).Release()
330 Вызывает UE::Trace::ThreadGroupEnd()
```

<a id="sym-1188322"></a>

## LowLevelTasks::FScheduler::StartWorkers::__anon399447550602

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 335 · function

```
LowLevelTasks::FScheduler::StartWorkers::__anon399447550602()
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [this, CreateThread, NumWorkers = NumForegroundWorkers, MaxWorkers = MaxForegroundWorkers]
336 Вызывает CreateThread(Private::ELocalQueueType::EForeground, TEXT("Foreground Workers"), TEXT("Foreground"), ForegroundCreationIndex, NumWorkers, MaxWorkers, WorkerPriority, WorkerAffinity, WorkerStackSize)
```

<a id="sym-1188323"></a>

## LowLevelTasks::FScheduler::StartWorkers::__anon399447550702

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 341 · function

```
LowLevelTasks::FScheduler::StartWorkers::__anon399447550702()
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this, CreateThread, NumWorkers = NumBackgroundWorkers, MaxWorkers = MaxBackgroundWorkers, ActualBackgroundPriority]
342 Вызывает CreateThread(Private::ELocalQueueType::EBackground, TEXT("Background Workers"), TEXT("Background"), BackgroundCreationIndex, NumWorkers, MaxWorkers, ActualBackgroundPriority, BackgroundAffinity, WorkerStackSize)
```

<a id="sym-1188324"></a>

## LowLevelTasks::FScheduler::IsOversubscriptionLimitReached

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 371 · function

```
bool LowLevelTasks::FScheduler::IsOversubscriptionLimitReached(ETaskPriority TaskPriority) const
```

AST · строки 371–387

```
373 Объявляет — const bool bIsBackgroundTask = TaskPriority >= ETaskPriority::ForegroundCount;
374 Если (bIsBackgroundTask)
376   Возвращает WaitingQueue[1].IsOversubscriptionLimitReached()
379 Иначе
383   Возвращает WaitingQueue[0].IsOversubscriptionLimitReached() && WaitingQueue[1].IsOversubscriptionLimitReached()
```

<a id="sym-1188325"></a>

## LowLevelTasks::FScheduler::GetOversubscriptionLimitReachedEvent

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 389 · function

```
FOversubscriptionLimitReached & LowLevelTasks::FScheduler::GetOversubscriptionLimitReachedEvent()
```

Границы Ctags · строки 389–392

```
391 Возвращает OversubscriptionLimitReachedEvent
```

<a id="sym-1188326"></a>

## LowLevelTasks::FScheduler::ExecuteTask

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 394 · function

```
FTask * LowLevelTasks::FScheduler::ExecuteTask(FTask * InTask)
```

AST · строки 394–437

```
396 Объявляет — FTask* ParentTask = FTask::ActiveTask;
397 Записывает в FTask::ActiveTask значение InTask
398 Объявляет — FTask* OutTask;
400 Если (!InTask->IsBackgroundTask())
402   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ExecuteForegroundTask)
403   Записывает в OutTask значение InTask->ExecuteTask()
405 Иначе
408   Объявляет — const bool bSkipPriorityChange = ParentTask || !GTaskGraphUseDynamicPrioritization || !FSchedulerTls::IsWorkerThread() || InTask->WasCanceledOrIsExpediting();
410   Объявляет — FRunnableThread* RunnableThread = nullptr;
411   Если (!bSkipPriorityChange)
415     Записывает в RunnableThread значение FRunnableThread::GetRunnableThread()
417     Вызывает checkSlow(RunnableThread && RunnableThread->GetThreadPriority() == WorkerPriority)
419     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LowerThreadPriority)
420     Вызывает RunnableThread->SetThreadPriority(BackgroundPriority)
424   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ExecuteBackgroundTask)
425   Записывает в OutTask значение InTask->ExecuteTask()
428   Если (!bSkipPriorityChange)
430     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RaiseThreadPriority)
431     Вызывает RunnableThread->SetThreadPriority(WorkerPriority)
435 Записывает в FTask::ActiveTask значение ParentTask
436 Возвращает OutTask
```

<a id="sym-1188327"></a>

## LowLevelTasks::FScheduler::StopWorkers

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 439 · function

```
void LowLevelTasks::FScheduler::StopWorkers(bool bDrainGlobalQueue)
```

AST · строки 439–489

```
442 Вызывает check(IsInGameThread())
443 Объявляет — uint32 OldActiveWorkers = ActiveWorkers.load(std::memory_order_relaxed);
444 Если (OldActiveWorkers != 0 && ActiveWorkers.compare_exchange_strong(OldActiveWorkers, 0, std::memory_order_relaxed))
446   Объявляет — UE::TUniqueLock Lock(WorkerThreadsCS);
448   Вызывает WaitingQueue[0].StartShutdown()
449   Вызывает WaitingQueue[1].StartShutdown()
453   Перебор — for (std::atomic<FThread*>& ThreadEntry : TArrayView<std::atomic<FThread*>>(WorkerThreads.Get(), WorkerLocalQueues.Num()))
455     Если (FThread* Thread = ThreadEntry.exchange(nullptr))
457       Вызывает Thread->Join()
458       Операция — delete Thread
462   Вызывает WaitingQueue[0].FinishShutdown()
463   Вызывает WaitingQueue[1].FinishShutdown()
465   Вызывает GameThreadLocalQueue.Reset()
466   Записывает в FSchedulerTls::GetTlsValuesRef().LocalQueue значение nullptr
468   Записывает в NextWorkerId значение 0
469   Вызывает WorkerThreads.Reset()
470   Вызывает WorkerLocalQueues.Reset()
471   Вызывает WorkerEvents.Reset()
473   Если (bDrainGlobalQueue)
475     Цикл — for (FTask* Task = QueueRegistry.DequeueGlobal(); Task != nullptr; Task = QueueRegistry.DequeueGlobal())
477       Цикл с условием — while(Task)
479         Если ((Task = ExecuteTask(Task)) != nullptr)
481           Вызывает verifySlow(Task->TryPrepareLaunch())
487   Вызывает QueueRegistry.Reset()
```

<a id="sym-1188328"></a>

## LowLevelTasks::FSchedulerTls::HasPendingWakeUp

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 491 · function

```
bool LowLevelTasks::FSchedulerTls::HasPendingWakeUp() const
```

AST · строки 491–515

```
493 Объявляет — UE::TUniqueLock ScopedLock(FImpl::ThreadTlsValuesMutex);
494 Вызывает FImpl::ProcessPendingTlsValuesNoLock()
496 Ветка препроцессора — #if PLATFORM_SUPPORTS_ASYMMETRIC_FENCES
498   Вызывает FPlatformMisc::AsymmetricThreadFenceHeavy()
499   Объявляет — constexpr std::memory_order MemoryOrder = std::memory_order_relaxed;
500   Ветка препроцессора — #else
501     Объявляет — constexpr std::memory_order MemoryOrder = std::memory_order_acquire;
504 Цикл — for (FTlsValues::TConstIterator It(FImpl::ThreadTlsValues); It; It.Next())
506   Объявляет — const FTlsValues& TlsValue = *It;
507   Если (TlsValue.ActiveScheduler != this && TlsValue.bPendingWakeUp.load(MemoryOrder))
510     Возвращает true
514 Возвращает false
```

<a id="sym-1188329"></a>

## LowLevelTasks::FScheduler::RestartWorkers

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 517 · function

```
void LowLevelTasks::FScheduler::RestartWorkers(uint32 NumForegroundWorkers,uint32 NumBackgroundWorkers,FThread::EForkable IsForkable,EThreadPriority InWorkerPriority,EThreadPriority InBackgroundPriority,uint64 InWorkerAffinity,uint64 InBackgroundAffinity,uint32 InWorkersStackSize)
```

AST · строки 517–529

```
519 Объявляет — UE::TUniqueLock Lock(WorkerThreadsCS);
520 Вызывает TemporaryShutdown.store(true, std::memory_order_release)
521 Цикл с условием — while (HasPendingWakeUp())
523   Вызывает FPlatformProcess::Yield()
525 Объявляет — const bool bDrainGlobalQueue = false;
526 Вызывает StopWorkers(bDrainGlobalQueue)
527 Вызывает StartWorkers(NumForegroundWorkers, NumBackgroundWorkers, IsForkable, InWorkerPriority, InBackgroundPriority, InWorkerAffinity, InBackgroundAffinity, InWorkersStackSize)
528 Вызывает TemporaryShutdown.store(false, std::memory_order_release)
```

<a id="sym-1188330"></a>

## LowLevelTasks::FScheduler::LaunchInternal

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 531 · function

```
void LowLevelTasks::FScheduler::LaunchInternal(FTask & Task,EQueuePreference QueuePreference,bool bWakeUpWorker)
```

AST · строки 531–633

```
533 Если (ActiveWorkers.load(std::memory_order_relaxed) || TemporaryShutdown.load(std::memory_order_acquire))
535   Объявляет — FTlsValues& LocalTlsValues = GetTlsValuesRef();
537   Объявляет — const bool bIsBackgroundTask = Task.IsBackgroundTask();
538   Объявляет — const bool bIsBackgroundWorker = LocalTlsValues.IsBackgroundWorker();
539   Объявляет — const bool bIsStandbyWorker = LocalTlsValues.IsStandbyWorker();
540   Объявляет — FSchedulerTls::FLocalQueueType* const CachedLocalQueue = LocalTlsValues.LocalQueue;
546   Если ((bIsBackgroundTask && !bIsBackgroundWorker) || bIsStandbyWorker)
548     Записывает в QueuePreference значение EQueuePreference::GlobalQueuePreference
552     Записывает в bWakeUpWorker значение true
554   Иначе
556     Обновляет bWakeUpWorker операцией |= с CachedLocalQueue == nullptr
560   Если (CachedLocalQueue && CachedLocalQueue == GameThreadLocalQueue.Get())
562     Записывает в QueuePreference значение EQueuePreference::LocalQueuePreference
563     Записывает в bWakeUpWorker значение true
566   Если (CachedLocalQueue && QueuePreference != EQueuePreference::GlobalQueuePreference)
568     Вызывает CachedLocalQueue->Enqueue(&Task, uint32(Task.GetPriority()))
570   Иначе
572     Вызывает QueueRegistry.Enqueue(&Task, uint32(Task.GetPriority()))
575   Если (bWakeUpWorker)
577     Ветка препроцессора — #if PLATFORM_SUPPORTS_ASYMMETRIC_FENCES
578       Объявляет — constexpr std::memory_order MemoryOrder = std::memory_order_relaxed;
579       Ветка препроцессора — #else
580         Объявляет — constexpr std::memory_order MemoryOrder = std::memory_order_seq_cst;
583     Объявляет — const bool bExternalThread = LocalTlsValues.ActiveScheduler != this || LocalTlsValues.WorkerType == EWorkerType::None;
584     Если (bExternalThread)
586       Ветка препроцессора — #if PLATFORM_SUPPORTS_ASYMMETRIC_FENCES
587         Вызывает FPlatformMisc::AsymmetricThreadFenceLight()
590       Вызывает LocalTlsValues.bPendingWakeUp.store(true, MemoryOrder)
592       Ветка препроцессора — #if PLATFORM_SUPPORTS_ASYMMETRIC_FENCES
593         Вызывает FPlatformMisc::AsymmetricThreadFenceLight()
596       Если (TemporaryShutdown.load(std::memory_order_acquire))
598         Вызывает LocalTlsValues.bPendingWakeUp.store(false, MemoryOrder)
599         Завершает вызов без значения
603     Если (!WakeUpWorker(bIsBackgroundTask) && !bIsBackgroundTask)
605       Вызывает WakeUpWorker(true)
608     Если (bExternalThread)
610       Ветка препроцессора — #if PLATFORM_SUPPORTS_ASYMMETRIC_FENCES
611         Вызывает FPlatformMisc::AsymmetricThreadFenceLight()
614       Вызывает LocalTlsValues.bPendingWakeUp.store(false, MemoryOrder)
616       Ветка препроцессора — #if PLATFORM_SUPPORTS_ASYMMETRIC_FENCES
617         Вызывает FPlatformMisc::AsymmetricThreadFenceLight()
622 Иначе
624   Объявляет — FTask* TaskPtr = &Task;
625   Цикл с условием — while (TaskPtr)
627     Если ((TaskPtr = ExecuteTask(TaskPtr)) != nullptr)
629       Вызывает verifySlow(TaskPtr->TryPrepareLaunch())
```

<a id="sym-1188331"></a>

## LowLevelTasks::FScheduler::IncrementOversubscription

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 635 · function

```
void LowLevelTasks::FScheduler::IncrementOversubscription()
```

AST · строки 635–648

```
637 Объявляет — FSchedulerTls::EWorkerType LocalWorkerType = FSchedulerTls::GetTlsValuesRef().WorkerType;
639 Если (LocalWorkerType != EWorkerType::None)
643   Вызывает CSV_CUSTOM_STAT(Scheduler, Oversubscription, 1, ECsvCustomStatOp::Accumulate)
645   Объявляет — const bool bPermitBackgroundWork = LocalWorkerType == FSchedulerTls::EWorkerType::Background;
646   Вызывает WaitingQueue[bPermitBackgroundWork].IncrementOversubscription()
```

<a id="sym-1188332"></a>

## LowLevelTasks::FScheduler::DecrementOversubscription

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 650 · function

```
void LowLevelTasks::FScheduler::DecrementOversubscription()
```

AST · строки 650–659

```
652 Объявляет — FSchedulerTls::EWorkerType LocalWorkerType = FSchedulerTls::GetTlsValuesRef().WorkerType;
654 Если (LocalWorkerType != EWorkerType::None)
656   Объявляет — const bool bPermitBackgroundWork = LocalWorkerType == FSchedulerTls::EWorkerType::Background;
657   Вызывает WaitingQueue[bPermitBackgroundWork].DecrementOversubscription()
```

<a id="sym-1188333"></a>

## LowLevelTasks::FTask::GetActiveTask

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 662 · function

```
const FTask * LowLevelTasks::FTask::GetActiveTask()
```

AST · строки 662–665

```
664 Возвращает ActiveTask
```

<a id="sym-1188334"></a>

## LowLevelTasks::FSchedulerTls::IsWorkerThread

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 668 · function

```
bool LowLevelTasks::FSchedulerTls::IsWorkerThread() const
```

AST · строки 668–672

```
670 Объявляет — FTlsValues& LocalTlsValues = FSchedulerTls::GetTlsValuesRef();
671 Возвращает LocalTlsValues.WorkerType != FSchedulerTls::EWorkerType::None && LocalTlsValues.ActiveScheduler == this
```

<a id="sym-1188335"></a>

## LowLevelTasks::FScheduler::TryExecuteTaskFrom

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 675 · function

```
bool LowLevelTasks::FScheduler::TryExecuteTaskFrom(Private::FWaitEvent * WaitEvent,QueueType * Queue,Private::FOutOfWork & OutOfWork,bool bPermitBackgroundWork)
```

AST с фрагментами · строки 675–710

```
677 Объявляет — bool AnyExecuted = false;
679 Объявляет — FTask* Task = (Queue->*DequeueFunction)(bPermitBackgroundWork);
680 Цикл с условием — while (Task)
682   Вызывает checkSlow(FTask::ActiveTask == nullptr)
684   Если (OutOfWork.Stop())
687     Если (bIsStandbyWorker == false)
691       Если (WaitingQueue[bPermitBackgroundWork].CancelWait(WaitEvent))
693         Если (!WakeUpWorker(bPermitBackgroundWork) && !GetTlsValuesRef().IsBackgroundWorker())
695           Вызывает WakeUpWorker(!bPermitBackgroundWork)
701   Записывает в AnyExecuted значение true
704   Если ((Task = ExecuteTask(Task)) != nullptr)
706     Вызывает verifySlow(Task->TryPrepareLaunch())
709 Возвращает AnyExecuted
```

<a id="sym-1188336"></a>

## LowLevelTasks::TCombinedQueue::TCombinedQueue

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 718 · function

```
LowLevelTasks::TCombinedQueue::TCombinedQueue(LocalQueueType * InGameThreadLocalQueue,LocalQueueType * InWorkerLocalQueue)
```

AST · строки 718–722

```
719 Инициализирует — : GameThreadLocalQueue(InGameThreadLocalQueue) , WorkerLocalQueue(InWorkerLocalQueue)
721 Пустое тело функции.
```

<a id="sym-1188337"></a>

## LowLevelTasks::TCombinedQueue::Dequeue

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 724 · function

```
FTask * LowLevelTasks::TCombinedQueue::Dequeue(bool bPermitBackgroundWork)
```

AST · строки 724–743

```
726 Объявляет — const int32 MaxPriority = bPermitBackgroundWork ? int32(ETaskPriority::Count) : int32(ETaskPriority::ForegroundCount);
728 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < MaxPriority; ++PriorityIndex)
730   Объявляет — FTask* Item = GameThreadLocalQueue->StealLocal(PriorityIndex);
731   Если (Item)
733     Возвращает Item
736   Записывает в Item значение WorkerLocalQueue->Dequeue(PriorityIndex)
737   Если (Item)
739     Возвращает Item
742 Возвращает nullptr
```

<a id="sym-1188338"></a>

## LowLevelTasks::FScheduler::StandbyLoop

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 746 · function

```
void LowLevelTasks::FScheduler::StandbyLoop(Private::FWaitEvent * WorkerEvent,FSchedulerTls::FLocalQueueType * WorkerLocalQueue,uint32 WaitCycles,bool bPermitBackgroundWork)
```

AST · строки 746–789

```
748 Объявляет — bool bPreparingStandby = false;
749 Объявляет — Private::FOutOfWork OutOfWork;
751 Операция — using FCombinedQueue = TCombinedQueue<FSchedulerTls::FLocalQueueType>;
752 Объявляет — FCombinedQueue CombinedQueue(GameThreadLocalQueue.Get(), WorkerLocalQueue);
754 Цикл с условием — while (true)
756   Объявляет — bool bExecutedSomething = false;
757   Цикл с условием — while (TryExecuteTaskFrom<FCombinedQueue, &FCombinedQueue::Dequeue, true>(WorkerEvent, &CombinedQueue, OutOfWork, bPermitBackgroundWork) || TryExecuteTaskFrom<FSchedulerTls::FLocalQueueType, &FSchedulerTls::FLocalQueueType::DequeueSteal, true>(WorkerEvent, WorkerLocalQueue, OutOfWork, bPermitBackgroundWork))
760     Записывает в bPreparingStandby значение false
761     Записывает в bExecutedSomething значение true
764     Вызывает WaitingQueue[bPermitBackgroundWork].ConditionalStandby(WorkerEvent)
768   Если (ActiveWorkers.load(std::memory_order_relaxed) == 0)
770     Вызывает OutOfWork.Stop()
771     Выходит из ближайшего цикла или switch — break;
774   Если (bExecutedSomething == false)
776     Если (!bPreparingStandby)
778       Вызывает OutOfWork.Start()
779       Вызывает WaitingQueue[bPermitBackgroundWork].PrepareStandby(WorkerEvent)
780       Записывает в bPreparingStandby значение true
782     Иначе
782       Если (WaitingQueue[bPermitBackgroundWork].CommitStandby(WorkerEvent, OutOfWork))
785         Записывает в bPreparingStandby значение false
```

<a id="sym-1188339"></a>

## LowLevelTasks::FScheduler::WorkerLoop

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 791 · function

```
void LowLevelTasks::FScheduler::WorkerLoop(Private::FWaitEvent * WorkerEvent,FSchedulerTls::FLocalQueueType * WorkerLocalQueue,uint32 WaitCycles,bool bPermitBackgroundWork)
```

AST · строки 791–834

```
793 Операция — using FCombinedQueue = TCombinedQueue<FSchedulerTls::FLocalQueueType>;
794 Объявляет — FCombinedQueue CombinedQueue(GameThreadLocalQueue.Get(), WorkerLocalQueue);
796 Объявляет — bool bPreparingWait = false;
797 Объявляет — Private::FOutOfWork OutOfWork;
798 Цикл с условием — while (true)
800   Объявляет — bool bExecutedSomething = false;
801   Цикл с условием — while (TryExecuteTaskFrom<FCombinedQueue, &FCombinedQueue::Dequeue, false>(WorkerEvent, &CombinedQueue, OutOfWork, bPermitBackgroundWork) || TryExecuteTaskFrom<FSchedulerTls::FLocalQueueType, &FSchedulerTls::FLocalQueueType::DequeueSteal, false>(WorkerEvent, WorkerLocalQueue, OutOfWork, bPermitBackgroundWork))
804     Записывает в bPreparingWait значение false
805     Записывает в bExecutedSomething значение true
809   Если (ActiveWorkers.load(std::memory_order_relaxed) == 0)
812     Если (OutOfWork.Stop())
814       Вызывает WaitingQueue[bPermitBackgroundWork].CancelWait(WorkerEvent)
816     Выходит из ближайшего цикла или switch — break;
819   Если (bExecutedSomething == false)
821     Если (!bPreparingWait)
823       Вызывает OutOfWork.Start()
824       Вызывает WaitingQueue[bPermitBackgroundWork].PrepareWait(WorkerEvent)
825       Записывает в bPreparingWait значение true
827     Иначе
827       Если (WaitingQueue[bPermitBackgroundWork].CommitWait(WorkerEvent, OutOfWork, WorkerSpinCycles, WaitCycles))
830         Записывает в bPreparingWait значение false
```

<a id="sym-1188340"></a>

## LowLevelTasks::FScheduler::WorkerMain

Source/Runtime/Core/Private/Async/Fundamental/Scheduler.cpp, строка 836 · function

```
void LowLevelTasks::FScheduler::WorkerMain(Private::FWaitEvent * WorkerEvent,FSchedulerTls::FLocalQueueType * WorkerLocalQueue,uint32 WaitCycles,bool bPermitBackgroundWork)
```

AST · строки 836–870

```
838 Объявляет — FTlsValues& LocalTlsValues = GetTlsValuesRef();
840 Вызывает checkSlow(LocalTlsValues.LocalQueue == nullptr)
841 Вызывает checkSlow(WorkerLocalQueue != nullptr)
842 Вызывает checkSlow(WorkerEvent != nullptr)
844 Объявляет — FTaskTagScope WorkerScope(ETaskTag::EWorkerThread);
845 Записывает в LocalTlsValues.ActiveScheduler значение this
847 Вызывает FMemory::SetupTLSCachesOnCurrentThread()
848 Записывает в LocalTlsValues.WorkerType значение bPermitBackgroundWork ? FSchedulerTls::EWorkerType::Background : FSchedulerTls::EWorkerType::Foreground
849 Вызывает LocalTlsValues.SetStandbyWorker(WorkerEvent->bIsStandby)
850 Записывает в LocalTlsValues.LocalQueue значение WorkerLocalQueue
853 Объявляет — Private::FOversubscriptionAllowedScope _(true);
855 Если (WorkerEvent->bIsStandby)
857   Вызывает StandbyLoop(WorkerEvent, WorkerLocalQueue, WaitCycles, bPermitBackgroundWork)
859 Иначе
861   Вызывает WorkerLoop(WorkerEvent, WorkerLocalQueue, WaitCycles, bPermitBackgroundWork)
865 Записывает в LocalTlsValues.LocalQueue значение nullptr
866 Записывает в LocalTlsValues.ActiveScheduler значение nullptr
867 Вызывает LocalTlsValues.SetStandbyWorker(false)
868 Записывает в LocalTlsValues.WorkerType значение FSchedulerTls::EWorkerType::None
869 Вызывает FMemory::ClearAndDisableTLSCachesOnCurrentThread()
```

<a id="sym-1188341"></a>

## Tasks2Tests::WaitForTask

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 20 · function

```
void Tasks2Tests::WaitForTask(FTask & Task)
```

AST · строки 20–27

```
23 Цикл с условием — while (!Task.IsCompleted())
25   Вызывает FPlatformProcess::YieldThread()
```

<a id="sym-1188342"></a>

## Tasks2Tests::WaitForTasks

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 29 · function

```
void Tasks2Tests::WaitForTasks(TArrayView<FTask> Tasks)
```

AST · строки 29–35

```
31 Перебор — for (FTask& Task : Tasks)
33   Вызывает WaitForTask(Task)
```

<a id="sym-1188343"></a>

## Tasks2Tests::ExpediteOrWaitForTask

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 43 · function

```
void Tasks2Tests::ExpediteOrWaitForTask(TSharedPtr<FTask> & Task)
```

AST · строки 43–52

```
45 Если (Task->TryExpedite())
47   Завершает вызов без значения
51 Вызывает WaitForTask(*Task)
```

<a id="sym-1188344"></a>

## Tasks2Tests::ExpediteOrWaitForTasks

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 54 · function

```
void Tasks2Tests::ExpediteOrWaitForTasks(TArrayView<TSharedPtr<FTask>> Tasks)
```

AST · строки 54–60

```
56 Перебор — for (TSharedPtr<FTask>& Task : Tasks)
58   Вызывает ExpediteOrWaitForTask(Task)
```

<a id="sym-1188345"></a>

## Tasks2Tests::EmptyPerfTest

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 64 · function

```
void Tasks2Tests::EmptyPerfTest(bool last)
```

AST · строки 64–202

```
66 Объявляет — const double Alpha = 0.01;
68 Если (last)
70   Вызывает UE_LOGF(LogTemp, Display, "--------------------------EMPTY Perf Test--------------------------------")
74 Объявляет — double StartTime = FPlatformTime::Seconds();
76 Объявляет — TArray<FTask> Tasks;
77 Вызывает Tasks.AddDefaulted(NumTasks)
79 Цикл — for (int i = 0; i < NumTasks; ++i)
81   Вызывает Tasks[i].Init(TEXT("Perf Test Basic"), [](){})
84 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
86 Цикл — for (int i = 0; i < NumTasks; ++i)
88   Вызывает TryLaunch(Tasks[i])
91 Вызывает WaitForTasks(Tasks)
93 Объявляет — double EndTime = FPlatformTime::Seconds();
94 Объявляет — double Total = EndTime - StartTime;
95 Объявляет — static double TotalAvg = Total;
96 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
98 Объявляет — double Spawned = SpawnedTime - StartTime;
99 Объявляет — static double SpawnedAvg = Spawned;
100 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
102 Объявляет — double End = EndTime - SpawnedTime;
103 Объявляет — static double EndAvg = End;
104 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
105 Если (last)
107   Вызывает UE_LOGF(LogTemp, Display, "EmptyBusyWaitGlobal Basic Performance:          Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
112 Объявляет — using namespace LowLevelTasks;
114 Объявляет — TArray<FTask> Tasks;
115 Вызывает Tasks.AddDefaulted(NumTasks)
117 Объявляет — double StartTime = FPlatformTime::Seconds();
119 Цикл — for (int i = 0; i < NumTasks; i++)
121   Вызывает Tasks[i].Init(TEXT("Empty Perf Test"), [](){})
124 Объявляет — FTask SignalTask;
125 Вызывает SignalTask.Init(TEXT("Empty Signal Task"), [&Tasks]() { for (int i = 0; i < NumTasks; i++) { TryLaunch(Tasks[i]); } })
133 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
135 Вызывает TryLaunch(SignalTask)
136 Вызывает WaitForTasks(Tasks)
137 Вызывает WaitForTask(SignalTask)
139 Объявляет — double EndTime = FPlatformTime::Seconds();
140 Объявляет — double Total = EndTime - StartTime;
141 Объявляет — static double TotalAvg = Total;
142 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
144 Объявляет — double Spawned = SpawnedTime - StartTime;
145 Объявляет — static double SpawnedAvg = Spawned;
146 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
148 Объявляет — double End = EndTime - SpawnedTime;
149 Объявляет — static double EndAvg = End;
150 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
151 Если (last)
153   Вызывает UE_LOGF(LogTemp, Display, "EmptyBusyWaitLocal Basic Performance:           Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
158 Объявляет — TArray<TAwaitableTask<void>> Tasks;
159 Вызывает Tasks.AddDefaulted(NumTasks)
161 Объявляет — double StartTime = FPlatformTime::Seconds();
163 Объявляет — TAwaitableTask<void> SignalTask;
164 Вызывает SignalTask.InitAndLaunch(TEXT("Empty Awaitable Signal Task"), [&Tasks]() { for (int i = 0; i < NumTasks; i++) { Tasks[i].InitAndLaunch(TEXT("Empty Awaitable Perf Test"), [](){}); } })
172 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
174 Вызывает SignalTask.Await()
175 Цикл — for (int i = 0; i < NumTasks; i++)
177   Вызывает Tasks[i].Await()
180 Объявляет — double EndTime = FPlatformTime::Seconds();
181 Объявляет — double Total = EndTime - StartTime;
182 Объявляет — static double TotalAvg = Total;
183 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
185 Объявляет — double Spawned = SpawnedTime - StartTime;
186 Объявляет — static double SpawnedAvg = Spawned;
187 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
189 Объявляет — double End = EndTime - SpawnedTime;
190 Объявляет — static double EndAvg = End;
191 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
192 Если (last)
194   Вызывает UE_LOGF(LogTemp, Display, "EmptyBusyWaitLocal Awaitable Performance:       Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
198 Если (last)
200   Вызывает UE_LOGF(LogTemp, Display, "--------------------------END EMPTY Perf Test-----------------------------")
```

<a id="sym-1188346"></a>

## Tasks2Tests::EmptyPerfTest::__anone6c558c90102

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 81 · function

```
Tasks2Tests::EmptyPerfTest::__anone6c558c90102()
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — []
81 Пустое тело функции.
```

<a id="sym-1188347"></a>

## Tasks2Tests::EmptyPerfTest::__anone6c558c90202

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 121 · function

```
Tasks2Tests::EmptyPerfTest::__anone6c558c90202()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Пустое тело функции.
```

<a id="sym-1188348"></a>

## Tasks2Tests::EmptyPerfTest::__anone6c558c90302

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 126 · function

```
Tasks2Tests::EmptyPerfTest::__anone6c558c90302()
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [&Tasks]
127 Цикл — for (int i = 0; i < NumTasks; i++)
129   Вызывает TryLaunch(Tasks[i])
```

<a id="sym-1188349"></a>

## Tasks2Tests::EmptyPerfTest::__anone6c558c90402

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 165 · function

```
Tasks2Tests::EmptyPerfTest::__anone6c558c90402()
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — [&Tasks]
166 Цикл — for (int i = 0; i < NumTasks; i++)
168   Вызывает Tasks[i].InitAndLaunch(TEXT("Empty Awaitable Perf Test"), [](){})
```

<a id="sym-1188350"></a>

## Tasks2Tests::EmptyPerfTest::__anone6c558c90402::__anone6c558c90502

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 168 · function

```
Tasks2Tests::EmptyPerfTest::__anone6c558c90402::__anone6c558c90502()
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — []
168 Пустое тело функции.
```

<a id="sym-1188351"></a>

## Tasks2Tests::BasicPerfTest

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 205 · function

```
void Tasks2Tests::BasicPerfTest(bool last)
```

AST · строки 205–333

```
207 Объявляет — const double Alpha = 0.01;
208 Если (last)
210   Вызывает UE_LOGF(LogTemp, Display, "--------------------------SIMPLE Perf Test--------------------------------")
213 Операция — struct Test { static int64 Fibonacci(int64 N) { if (N > 2) { int64 Res1 = Test::Fibonacci(N - 1); int64 Res2 = Test::Fibonacci(N - 2); return Res1 + Res2; } return 1; } }
227 Объявляет — static int64 SGarbage = 0;
228 Объявляет — static int64 STestVal = 15;
230 Объявляет — volatile int64& Garbage = SGarbage;
231 Объявляет — volatile int64& TestVal = STestVal;
234 Объявляет — using namespace LowLevelTasks;
235 Объявляет — TArray<TSharedPtr<FTask>> Tasks;
236 Вызывает Tasks.AddDefaulted(NumTasks)
238 Объявляет — double StartTime = FPlatformTime::Seconds();
240 Перебор — for (TSharedPtr<FTask>& Task : Tasks)
242   Записывает в Task значение MakeShared<FTask>()
243   Вызывает Task->Init(TEXT("Perf Test"), [&Garbage, &TestVal, Task]() { Garbage = Test::Fibonacci(TestVal); })
249 Объявляет — TSharedPtr<FTask> SignalTask = MakeShared<FTask>();
250 Вызывает SignalTask->Init(TEXT("Signal Task"), [&Tasks]() { for (int i = 0; i < NumTasks; i++) { TryLaunch(*Tasks[i]); } })
258 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
260 Вызывает TryLaunch(*SignalTask)
261 Вызывает ExpediteOrWaitForTasks(Tasks)
262 Вызывает ExpediteOrWaitForTask(SignalTask)
264 Объявляет — double EndTime = FPlatformTime::Seconds();
265 Объявляет — double Total = EndTime - StartTime;
266 Объявляет — static double TotalAvg = Total;
267 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
269 Объявляет — double Spawned = SpawnedTime - StartTime;
270 Объявляет — static double SpawnedAvg = Spawned;
271 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
273 Объявляет — double End = EndTime - SpawnedTime;
274 Объявляет — static double EndAvg = End;
275 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
277 Если (last)
279   Вызывает UE_LOGF(LogTemp, Display, "FibworkBusyWait Basic Performance:              Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
284 Объявляет — TArray<TAwaitableTask<int64>> Tasks;
285 Вызывает Tasks.AddDefaulted(NumTasks)
287 Объявляет — double StartTime = FPlatformTime::Seconds();
289 Объявляет — TAwaitableTask<void> SignalTask;
290 Вызывает SignalTask.InitAndLaunch(TEXT("Simple Awaitable Signal Task"), [&Tasks, &TestVal]() { for (int i = 0; i < NumTasks; i++) { Tasks[i].InitAndLaunch(TEXT("Simple Awaitable Perf Test"), [&TestVal]() { return Test::Fibonacci(TestVal); }); } })
301 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
303 Вызывает SignalTask.Await()
304 Цикл — for (int i = 0; i < NumTasks; i++)
306   Записывает в Garbage значение Tasks[i].Await()
309 Объявляет — double EndTime = FPlatformTime::Seconds();
310 Объявляет — double Total = EndTime - StartTime;
311 Объявляет — static double TotalAvg = Total;
312 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
314 Объявляет — double Spawned = SpawnedTime - StartTime;
315 Объявляет — static double SpawnedAvg = Spawned;
316 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
318 Объявляет — double End = EndTime - SpawnedTime;
319 Объявляет — static double EndAvg = End;
320 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
322 Если (last)
324   Вызывает UE_LOGF(LogTemp, Display, "FibworkBusyWait Awaitable Performance:          Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
328 Если (last)
330   Вызывает UE_LOGF(LogTemp, Display, "--------------------------END SIMPLE Perf Test--------------------------------")
332 Операция — SGarbage++
```

<a id="sym-1188352"></a>

## Tasks2Tests::BasicPerfTest::Test::Fibonacci

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 215 · function

```
int64 Tasks2Tests::BasicPerfTest::Test::Fibonacci(int64 N)
```

AST · строки 215–224

```
217 Если (N > 2)
219   Объявляет — int64 Res1 = Test::Fibonacci(N - 1);
220   Объявляет — int64 Res2 = Test::Fibonacci(N - 2);
221   Возвращает Res1 + Res2
223 Возвращает 1
```

<a id="sym-1188353"></a>

## Tasks2Tests::BasicPerfTest::__anone6c558c90602

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 244 · function

```
Tasks2Tests::BasicPerfTest::__anone6c558c90602()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [&Garbage, &TestVal, Task]
245 Записывает в Garbage значение Test::Fibonacci(TestVal)
```

<a id="sym-1188354"></a>

## Tasks2Tests::BasicPerfTest::__anone6c558c90702

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 251 · function

```
Tasks2Tests::BasicPerfTest::__anone6c558c90702()
```

Лямбда AST · строки 251–256

```
250 Захват лямбды — [&Tasks]
252 Цикл — for (int i = 0; i < NumTasks; i++)
254   Вызывает TryLaunch(*Tasks[i])
```

<a id="sym-1188355"></a>

## Tasks2Tests::BasicPerfTest::__anone6c558c90802

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 291 · function

```
Tasks2Tests::BasicPerfTest::__anone6c558c90802()
```

Лямбда AST · строки 291–299

```
290 Захват лямбды — [&Tasks, &TestVal]
292 Цикл — for (int i = 0; i < NumTasks; i++)
294   Вызывает Tasks[i].InitAndLaunch(TEXT("Simple Awaitable Perf Test"), [&TestVal]() { return Test::Fibonacci(TestVal); })
```

<a id="sym-1188356"></a>

## Tasks2Tests::BasicPerfTest::__anone6c558c90802::__anone6c558c90902

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 295 · function

```
Tasks2Tests::BasicPerfTest::__anone6c558c90802::__anone6c558c90902()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&TestVal]
296 Возвращает Test::Fibonacci(TestVal)
```

<a id="sym-1188357"></a>

## Tasks2Tests::StealingPerfTest

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 336 · function

```
void Tasks2Tests::StealingPerfTest(bool last)
```

AST · строки 336–514

```
338 Объявляет — const double Alpha = 0.01;
339 Объявляет — static int64 SGarbage = 0;
340 Объявляет — static int64 STestVal = 13;
341 Объявляет — static int64 STheshold = 11;
343 Объявляет — using namespace LowLevelTasks;
344 Операция — struct Test { static int64 Fibonacci(int64 N) { if (N > 2) { int64 Res1 = Test::Fibonacci(N - 1); int64 Res2 = Test::Fibonacci(N - 2); return Res1 + Res2; } return 1; } static int64 FibonacciTasksBasic(int64 N) { if (N > STheshold) { int64 Res1, Res2; // autodelete will allow us to expedite the task without regard to lifetime TSharedPtr<FTask> Task1 = MakeShared<FTask>(); TSharedPtr<FTask> Task2 = MakeShared<FTask>(); Task1->Init(TEXT("Basic Fibonacci Test1"), ETaskPriority::Normal, [&Res1, Task1, N]() { Res1 = Test::FibonacciTasksBasic(N - 1); }); TryLaunch(*Task1); Task2->Init(TEXT("Basic Fibonacci Test2"), ETaskPriority::Normal, [&Res2, Task2, N]() { Res2 = Test::FibonacciTasksBasic(N - 2); }); TryLaunch(*Task2); ExpediteOrWaitForTask(Task2); ExpediteOrWaitForTask(Task1); return Res1 + Res2; } return Fibonacci(N); } static int64 FibonacciTasksAwaitable(int64 N) { if (N > STheshold) { TAwaitableTask<int64> Task1, Task2; Task1.InitAndLaunch(TEXT("Awaitable Fibonacci Test1"), [N]() { return Test::FibonacciTasksBasic(N - 1); }); Task2.InitAndLaunch(TEXT("Awaitable Fibonacci Test2"), [N]() { return Test::FibonacciTasksBasic(N - 2); }); return Task2.Await() + Task1.Await(); } return Fibonacci(N); } }
407 Если (last)
409   Вызывает UE_LOGF(LogTemp, Display, "--------------------------STEALING Perf Test--------------------------------")
411 Объявляет — volatile int64& Garbage = SGarbage;
412 Объявляет — volatile int64& TestVal = STestVal;
415 Объявляет — TArray<TSharedPtr<FTask>> Tasks;
416 Вызывает Tasks.AddDefaulted(NumTasks)
418 Объявляет — double StartTime = FPlatformTime::Seconds();
420 Перебор — for (TSharedPtr<FTask>& Task : Tasks)
422   Записывает в Task значение MakeShared<FTask>()
423   Вызывает Task->Init(TEXT("Perf Test Stealing"), ETaskPriority::Normal, [&Garbage, &TestVal, Task]() { Garbage = Test::FibonacciTasksBasic(TestVal); })
429 Объявляет — TSharedPtr<FTask> SignalTask = MakeShared<FTask>();
430 Вызывает SignalTask->Init(TEXT("Signal Task"), [&Tasks]() { for (int32 Index = 0; Index < NumTasks; Index++) { TryLaunch(*Tasks[Index]); } })
438 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
440 Вызывает TryLaunch(*SignalTask)
441 Вызывает ExpediteOrWaitForTasks(Tasks)
442 Вызывает ExpediteOrWaitForTask(SignalTask)
444 Объявляет — double EndTime = FPlatformTime::Seconds();
445 Объявляет — double Total = EndTime - StartTime;
446 Объявляет — static double TotalAvg = Total;
447 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
449 Объявляет — double Spawned = SpawnedTime - StartTime;
450 Объявляет — static double SpawnedAvg = Spawned;
451 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
453 Объявляет — double End = EndTime - SpawnedTime;
454 Объявляет — static double EndAvg = End;
455 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
457 Если (last)
459   Вызывает UE_LOGF(LogTemp, Display, "FibworkBusyWaitStealing Basic Performance:      Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
464 Объявляет — TArray<TAwaitableTask<int64>> Tasks;
465 Вызывает Tasks.AddDefaulted(NumTasks)
467 Объявляет — double StartTime = FPlatformTime::Seconds();
469 Объявляет — TAwaitableTask<void> SignalTask;
470 Вызывает SignalTask.InitAndLaunch(TEXT("Stealing Awaitable Signal Task"), [&Tasks, &TestVal]() { for (int i = 0; i < NumTasks; i++) { Tasks[i].InitAndLaunch(TEXT("Stealing Awaitable Perf Test"), [&TestVal]() { return Test::FibonacciTasksAwaitable(TestVal); }); //Tasks[i].Await(); } })
482 Объявляет — double SpawnedTime = FPlatformTime::Seconds();
484 Вызывает SignalTask.Await()
485 Цикл — for (int i = 0; i < NumTasks; i++)
487   Записывает в Garbage значение Tasks[i].Await()
490 Объявляет — double EndTime = FPlatformTime::Seconds();
491 Объявляет — double Total = EndTime - StartTime;
492 Объявляет — static double TotalAvg = Total;
493 Записывает в TotalAvg значение (Alpha * Total) + (1.0 - Alpha) * TotalAvg
495 Объявляет — double Spawned = SpawnedTime - StartTime;
496 Объявляет — static double SpawnedAvg = Spawned;
497 Записывает в SpawnedAvg значение (Alpha * Spawned) + (1.0 - Alpha) * SpawnedAvg
499 Объявляет — double End = EndTime - SpawnedTime;
500 Объявляет — static double EndAvg = End;
501 Записывает в EndAvg значение (Alpha * End) + (1.0 - Alpha) * EndAvg
503 Если (last)
505   Вызывает UE_LOGF(LogTemp, Display, "FibworkBusyWaitStealing Awaitable Performance:  Spawning %d tasks took %f (%f avg) secs total, %f (%f avg) secs spawning and %f (%f avg) secs dispatching", NumTasks, Total, TotalAvg, Spawned, SpawnedAvg, End, EndAvg)
509 Если (last)
511   Вызывает UE_LOGF(LogTemp, Display, "--------------------------END STEALING Perf Test--------------------------------")
513 Операция — SGarbage++
```

<a id="sym-1188358"></a>

## Tasks2Tests::StealingPerfTest::Test::Fibonacci

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 346 · function

```
int64 Tasks2Tests::StealingPerfTest::Test::Fibonacci(int64 N)
```

AST · строки 346–355

```
348 Если (N > 2)
350   Объявляет — int64 Res1 = Test::Fibonacci(N - 1);
351   Объявляет — int64 Res2 = Test::Fibonacci(N - 2);
352   Возвращает Res1 + Res2
354 Возвращает 1
```

<a id="sym-1188359"></a>

## Tasks2Tests::StealingPerfTest::Test::FibonacciTasksBasic

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 357 · function

```
int64 Tasks2Tests::StealingPerfTest::Test::FibonacciTasksBasic(int64 N)
```

AST · строки 357–384

```
359 Если (N > STheshold)
361   Объявляет — int64 Res1, Res2;
364   Объявляет — TSharedPtr<FTask> Task1 = MakeShared<FTask>();
365   Объявляет — TSharedPtr<FTask> Task2 = MakeShared<FTask>();
367   Вызывает Task1->Init(TEXT("Basic Fibonacci Test1"), ETaskPriority::Normal, [&Res1, Task1, N]() { Res1 = Test::FibonacciTasksBasic(N - 1); })
371   Вызывает TryLaunch(*Task1)
373   Вызывает Task2->Init(TEXT("Basic Fibonacci Test2"), ETaskPriority::Normal, [&Res2, Task2, N]() { Res2 = Test::FibonacciTasksBasic(N - 2); })
377   Вызывает TryLaunch(*Task2)
379   Вызывает ExpediteOrWaitForTask(Task2)
380   Вызывает ExpediteOrWaitForTask(Task1)
381   Возвращает Res1 + Res2
383 Возвращает Fibonacci(N)
```

<a id="sym-1188360"></a>

## Tasks2Tests::StealingPerfTest::Test::FibonacciTasksBasic::__anone6c558c90a02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 368 · function

```
Tasks2Tests::StealingPerfTest::Test::FibonacciTasksBasic::__anone6c558c90a02()
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [&Res1, Task1, N]
369 Записывает в Res1 значение Test::FibonacciTasksBasic(N - 1)
```

<a id="sym-1188361"></a>

## Tasks2Tests::StealingPerfTest::Test::FibonacciTasksBasic::__anone6c558c90b02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 374 · function

```
Tasks2Tests::StealingPerfTest::Test::FibonacciTasksBasic::__anone6c558c90b02()
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [&Res2, Task2, N]
375 Записывает в Res2 значение Test::FibonacciTasksBasic(N - 2)
```

<a id="sym-1188362"></a>

## Tasks2Tests::StealingPerfTest::Test::FibonacciTasksAwaitable

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 386 · function

```
int64 Tasks2Tests::StealingPerfTest::Test::FibonacciTasksAwaitable(int64 N)
```

AST · строки 386–404

```
388 Если (N > STheshold)
390   Объявляет — TAwaitableTask<int64> Task1, Task2;
391   Вызывает Task1.InitAndLaunch(TEXT("Awaitable Fibonacci Test1"), [N]() { return Test::FibonacciTasksBasic(N - 1); })
396   Вызывает Task2.InitAndLaunch(TEXT("Awaitable Fibonacci Test2"), [N]() { return Test::FibonacciTasksBasic(N - 2); })
401   Возвращает Task2.Await() + Task1.Await()
403 Возвращает Fibonacci(N)
```

<a id="sym-1188363"></a>

## Tasks2Tests::StealingPerfTest::Test::FibonacciTasksAwaitable::__anone6c558c90c02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 392 · function

```
Tasks2Tests::StealingPerfTest::Test::FibonacciTasksAwaitable::__anone6c558c90c02()
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [N]
393 Возвращает Test::FibonacciTasksBasic(N - 1)
```

<a id="sym-1188364"></a>

## Tasks2Tests::StealingPerfTest::Test::FibonacciTasksAwaitable::__anone6c558c90d02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 397 · function

```
Tasks2Tests::StealingPerfTest::Test::FibonacciTasksAwaitable::__anone6c558c90d02()
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [N]
398 Возвращает Test::FibonacciTasksBasic(N - 2)
```

<a id="sym-1188365"></a>

## Tasks2Tests::StealingPerfTest::__anone6c558c90e02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 424 · function

```
Tasks2Tests::StealingPerfTest::__anone6c558c90e02()
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [&Garbage, &TestVal, Task]
425 Записывает в Garbage значение Test::FibonacciTasksBasic(TestVal)
```

<a id="sym-1188366"></a>

## Tasks2Tests::StealingPerfTest::__anone6c558c90f02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 431 · function

```
Tasks2Tests::StealingPerfTest::__anone6c558c90f02()
```

Лямбда AST · строки 431–436

```
430 Захват лямбды — [&Tasks]
432 Цикл — for (int32 Index = 0; Index < NumTasks; Index++)
434   Вызывает TryLaunch(*Tasks[Index])
```

<a id="sym-1188367"></a>

## Tasks2Tests::StealingPerfTest::__anone6c558c91002

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 471 · function

```
Tasks2Tests::StealingPerfTest::__anone6c558c91002()
```

Лямбда AST · строки 471–480

```
470 Захват лямбды — [&Tasks, &TestVal]
472 Цикл — for (int i = 0; i < NumTasks; i++)
474   Вызывает Tasks[i].InitAndLaunch(TEXT("Stealing Awaitable Perf Test"), [&TestVal]() { return Test::FibonacciTasksAwaitable(TestVal); })
```

<a id="sym-1188368"></a>

## Tasks2Tests::StealingPerfTest::__anone6c558c91002::__anone6c558c91102

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 475 · function

```
Tasks2Tests::StealingPerfTest::__anone6c558c91002::__anone6c558c91102()
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [&TestVal]
476 Возвращает Test::FibonacciTasksAwaitable(TestVal)
```

<a id="sym-1188369"></a>

## Tasks2Tests::FTasksPerfTests2::RunTest

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 518 · function

```
bool Tasks2Tests::FTasksPerfTests2::RunTest(const FString & Parameters)
```

AST · строки 518–527

```
520 Цикл — for(int i = 0; i <= 100; i++)
522   Вызывает EmptyPerfTest<10000>(i == 100)
523   Вызывает BasicPerfTest<10000>(i == 100)
524   Вызывает StealingPerfTest<10000>(i == 100)
526 Возвращает true
```

<a id="sym-1188370"></a>

## Tasks2Tests::FTasksLocalGlobalPriorities::RunTest

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 530 · function

```
bool Tasks2Tests::FTasksLocalGlobalPriorities::RunTest(const FString & Parameters)
```

AST · строки 530–583

```
532 Объявляет — using namespace LowLevelTasks;
535 Вызывает LowLevelTasks::FScheduler::Get().RestartWorkers(0, 1)
537 Объявляет — FTask RootTask;
538 Объявляет — FTask LocalTask;
539 Объявляет — FTask GlobalTask;
541 Объявляет — std::atomic_bool GlobalRun{ false };
542 Объявляет — std::atomic_bool LocalRun{ false };
548 Вызывает LocalTask.Init(TEXT("LocalTask"), ETaskPriority::BackgroundNormal, [&]() { LocalRun = true; verify(GlobalRun == true); } )
556 Вызывает GlobalTask.Init(TEXT("GlobalTask"), ETaskPriority::BackgroundHigh, [&]() { GlobalRun = true; verify(LocalRun == false); } )
564 Вызывает RootTask.Init( TEXT("RootTask"), ETaskPriority::BackgroundNormal, [&]() { // Both task are launched from inside a worker with no additional wake up so that both task should end up being run in the same worker verify(TryLaunch(LocalTask, EQueuePreference::LocalQueuePreference, false /*bWakeUpWorker*/)); verify(TryLaunch(GlobalTask, EQueuePreference::GlobalQueuePreference, false /*bWakeUpWorker*/)); })
573 Вызывает TryLaunch(RootTask)
575 Цикл с условием — while (!LocalTask.IsCompleted())
575 Операция — ;
576 Цикл с условием — while (!GlobalTask.IsCompleted())
576 Операция — ;
577 Вызывает verify(GlobalRun == true)
578 Вызывает verify(LocalRun == true)
580 Вызывает LowLevelTasks::FScheduler::Get().RestartWorkers()
582 Возвращает true
```

<a id="sym-1188371"></a>

## Tasks2Tests::FTasksLocalGlobalPriorities::RunTest::__anone6c558c91202

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 550 · function

```
Tasks2Tests::FTasksLocalGlobalPriorities::RunTest::__anone6c558c91202()
```

Лямбда AST · строки 550–553

```
549 Захват лямбды — [&]
551 Записывает в LocalRun значение true
552 Вызывает verify(GlobalRun == true)
```

<a id="sym-1188372"></a>

## Tasks2Tests::FTasksLocalGlobalPriorities::RunTest::__anone6c558c91302

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 558 · function

```
Tasks2Tests::FTasksLocalGlobalPriorities::RunTest::__anone6c558c91302()
```

Лямбда AST · строки 558–561

```
557 Захват лямбды — [&]
559 Записывает в GlobalRun значение true
560 Вызывает verify(LocalRun == false)
```

<a id="sym-1188373"></a>

## Tasks2Tests::FTasksLocalGlobalPriorities::RunTest::__anone6c558c91402

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 567 · function

```
Tasks2Tests::FTasksLocalGlobalPriorities::RunTest::__anone6c558c91402()
```

Лямбда AST · строки 567–571

```
566 Захват лямбды — [&]
569 Вызывает verify(TryLaunch(LocalTask, EQueuePreference::LocalQueuePreference, false /*bWakeUpWorker*/))
570 Вызывает verify(TryLaunch(GlobalTask, EQueuePreference::GlobalQueuePreference, false /*bWakeUpWorker*/))
```

<a id="sym-1188374"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 586 · function

```
bool Tasks2Tests::FTasksUnitTests2::RunTest(const FString & Parameters)
```

AST · строки 586–717

```
588 Объявляет — using namespace LowLevelTasks;
590 Цикл — for (uint32 TestCancel = 0; TestCancel < 2; TestCancel++)
594   Объявляет — uint32 TestValue = 1337;
596   Объявляет — FTask Task;
597   Вызывает Task.Init(TEXT("Basic Test"), [&TestValue]() { TestValue = 42; })
601   Вызывает verify(Task.TryCancel(ECancellationFlags::PrelaunchCancellation))
602   Вызывает verify(Task.TryRevive())
603   Вызывает TryLaunch(Task)
605   Объявляет — bool WasCanceled = TestCancel && Task.TryCancel();
606   Если (WasCanceled)
608     Записывает в WasCanceled значение !Task.TryRevive()
610   Вызывает WaitForTask(Task)
612   Если (WasCanceled)
614     Вызывает verify(TestValue == 1337)
616   Иначе
618     Вызывает verify(TestValue == 42)
624   Объявляет — uint32 TestValue = 1337;
626   Операция — using FTaskHandle = TSharedPtr<FTask, ESPMode::ThreadSafe>;
627   Объявляет — FTaskHandle TaskHandle = MakeShared<FTask, ESPMode::ThreadSafe>();
629   Вызывает TaskHandle->Init(TEXT("Refcounted Test"), [&TestValue, TaskHandle]() { TestValue = 42; })
633   Вызывает TryLaunch(*TaskHandle)
635   Объявляет — bool WasCanceled = TestCancel && TaskHandle->TryCancel();
636   Вызывает WaitForTask(*TaskHandle)
638   Если (WasCanceled)
640     Вызывает verify(TestValue == 1337)
642   Иначе
644     Вызывает verify(TestValue == 42)
650   Объявляет — uint32 TestValue = 1337;
652   Объявляет — FTask Task;
653   Вызывает Task.Init(TEXT("expedite Test"), [&TestValue]() { TestValue = 42; })
657   Вызывает verify(!Task.TryExpedite())
658   Вызывает TryLaunch(Task)
659   Вызывает Task.TryExpedite()
661   Вызывает verify(!Task.TryCancel())
662   Вызывает WaitForTask(Task)
664   Вызывает verify(TestValue == 42)
670 Объявляет — uint32 TestValue = 1337;
672 Объявляет — TAwaitableTask<void> Task;
673 Вызывает Task.InitAndLaunch(TEXT("Awaitable Test"), [&TestValue]() { TestValue = 42; })
678 Вызывает Task.Await()
679 Вызывает verify(TestValue == 42)
684 Объявляет — uint32* TestValue = new uint32(1337);
686 Операция — using FTaskHandle = TUniquePtr<FTask>;
687 Объявляет — FTaskHandle TaskHandle = MakeUnique<FTask>();
688 Объявляет — FTask& Task = *TaskHandle;
689 Вызывает Task.Init(TEXT("Uniqueptr Test"), [TestValue, TaskHandle = MoveTemp(TaskHandle)]() { *TestValue = 42; delete TestValue; })
694 Вызывает TryLaunch(Task)
699 Объявляет — uint32 TestValue = 1337;
701 Объявляет — FTask TaskA;
702 Объявляет — FTask TaskB;
703 Вызывает TaskB.Init(TEXT("TaskB"), [&TestValue]() { TestValue = 42; })
707 Вызывает TaskA.Init(TEXT("TaskA"), [&TaskB]() -> FTask* { return &TaskB; })
711 Вызывает verify(TryLaunch(TaskA))
712 Вызывает WaitForTask(TaskB)
714 Вызывает verify(TestValue == 42)
716 Возвращает true
```

<a id="sym-1188375"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91502

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 598 · function

```
Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91502()
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [&TestValue]
599 Записывает в TestValue значение 42
```

<a id="sym-1188376"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91602

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 630 · function

```
Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91602()
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [&TestValue, TaskHandle]
631 Записывает в TestValue значение 42
```

<a id="sym-1188377"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91702

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 654 · function

```
Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91702()
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [&TestValue]
655 Записывает в TestValue значение 42
```

<a id="sym-1188378"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91802

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 674 · function

```
Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91802()
```

Лямбда AST · строки 674–676

```
673 Захват лямбды — [&TestValue]
675 Записывает в TestValue значение 42
```

<a id="sym-1188379"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91902

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 690 · function

```
Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91902()
```

Лямбда AST · строки 690–693

```
689 Захват лямбды — [TestValue, TaskHandle = MoveTemp(TaskHandle)]
691 Записывает в *TestValue значение 42
692 Операция — delete TestValue
```

<a id="sym-1188380"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91a02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 704 · function

```
Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91a02()
```

Лямбда AST · строки 704–706

```
703 Захват лямбды — [&TestValue]
705 Записывает в TestValue значение 42
```

<a id="sym-1188381"></a>

## Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91b02

Source/Runtime/Core/Private/Async/Fundamental/UnitTests.cpp, строка 708 · function

```
FTask * Tasks2Tests::FTasksUnitTests2::RunTest::__anone6c558c91b02()
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [&TaskB]
709 Возвращает &TaskB
```

<a id="sym-1188382"></a>

## LowLevelTasks::Impl::NonEmptyEventScope::NonEmptyEventScope

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 49 · function

```
LowLevelTasks::Impl::NonEmptyEventScope::NonEmptyEventScope()
```

AST · строки 49–52

```
50 Инициализирует — : StartCycle(FPlatformTime::Cycles64())
51 Пустое тело функции.
```

<a id="sym-1188383"></a>

## LowLevelTasks::Impl::NonEmptyEventScope::~NonEmptyEventScope

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 53 · function

```
LowLevelTasks::Impl::NonEmptyEventScope::~NonEmptyEventScope()
```

AST · строки 53–58

```
55 Цикл с условием — while (StartCycle == FPlatformTime::Cycles64())
```

<a id="sym-1188384"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 73 · prototype

```
UE_DISABLE_OPTIMIZATION CSV_DECLARE_CATEGORY_EXTERN(Scheduler)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1188385"></a>

## LowLevelTasks::Private::WaitingQueueImpl::GetActiveThreadCount

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 101 · function

```
uint64 LowLevelTasks::Private::WaitingQueueImpl::GetActiveThreadCount(uint64 StandbyState)
```

AST · строки 101–105

```
104 Возвращает (StandbyState & WaiterMask) >> WaiterShift
```

<a id="sym-1188386"></a>

## LowLevelTasks::Private::WaitingQueueImpl::EnterWait

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 107 · function

```
void LowLevelTasks::Private::WaitingQueueImpl::EnterWait(FWaitEvent * Node)
```

AST · строки 107–126

```
114 Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
115 Объявляет — Private::FOversubscriptionAllowedScope _(false /* Disallow oversubscription for this wait */);
119 Вызывает FMemory::MarkTLSCachesAsUnusedOnCurrentThread()
121 Вызывает Node->Event->Wait()
125 Вызывает FMemory::MarkTLSCachesAsUsedOnCurrentThread()
```

<a id="sym-1188387"></a>

## LowLevelTasks::Private::FWaitingQueue::Init

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 129 · function

```
void LowLevelTasks::Private::FWaitingQueue::Init(uint32 InThreadCount,uint32 InMaxThreadCount,TFunction<void ()> InCreateThread,uint32 InActiveThreadCount)
```

AST · строки 129–145

```
131 Объявляет — using namespace WaitingQueueImpl;
133 Записывает в ThreadCount значение InThreadCount
134 Записывает в MaxThreadCount значение InMaxThreadCount
135 Записывает в CreateThread значение InCreateThread
136 Записывает в Oversubscription значение 0
137 Записывает в bIsShuttingDown значение false
138 Записывает в State значение StackMask
142 Записывает в StandbyState значение StackMask | ((uint64(InActiveThreadCount) << WaiterBits) & WaiterMask)
144 Вызывает check(NodesArray.Num() < (1ull << WaiterBits) - 1)
```

<a id="sym-1188388"></a>

## LowLevelTasks::Private::FWaitingQueue::FinishShutdown

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 147 · function

```
void LowLevelTasks::Private::FWaitingQueue::FinishShutdown()
```

AST · строки 147–153

```
149 Объявляет — using namespace WaitingQueueImpl;
151 Вызывает check((State & (StackMask | WaiterMask)) == StackMask)
152 Вызывает check((StandbyState & StackMask) == StackMask)
```

<a id="sym-1188389"></a>

## LowLevelTasks::Private::FWaitingQueue::PrepareWait

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 155 · function

```
void LowLevelTasks::Private::FWaitingQueue::PrepareWait(FWaitEvent * Node)
```

AST · строки 155–162

```
157 Объявляет — using namespace WaitingQueueImpl;
159 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_PrepareWait)
161 Вызывает State.fetch_add(WaiterInc, std::memory_order_relaxed)
```

<a id="sym-1188390"></a>

## LowLevelTasks::Private::FWaitingQueue::IsOversubscriptionLimitReached

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 164 · function

```
bool LowLevelTasks::Private::FWaitingQueue::IsOversubscriptionLimitReached() const
```

AST · строки 164–167

```
166 Возвращает Oversubscription.load(std::memory_order_relaxed) >= MaxThreadCount
```

<a id="sym-1188391"></a>

## LowLevelTasks::Private::FWaitingQueue::CheckState

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 169 · function

```
void LowLevelTasks::Private::FWaitingQueue::CheckState(uint64 InState,bool bInIsWaiter)
```

AST · строки 169–183

```
171 Объявляет — using namespace WaitingQueueImpl;
173 Операция — static_assert(EpochBits >= 20, "Not enough bits to prevent ABA problem");
174 Ветка препроцессора — #if WITH_WAITINGQUEUE_CHECK
175   Объявляет — const uint64 Waiters = (InState & WaiterMask) >> WaiterShift;
176   Объявляет — const uint64 Signals = (InState & SignalMask) >> SignalShift;
177   Вызывает check(Waiters >= Signals)
178   Вызывает check(Waiters < (1 << WaiterBits) - 1)
179   Вызывает check(!bInIsWaiter || Waiters > 0)
180   Операция — (void)Waiters
181   Операция — (void)Signals
```

<a id="sym-1188392"></a>

## LowLevelTasks::Private::FWaitingQueue::CheckStandbyState

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 185 · function

```
void LowLevelTasks::Private::FWaitingQueue::CheckStandbyState(uint64 InState)
```

AST с фрагментами · строки 185–197

```
187 Объявляет — using namespace WaitingQueueImpl;
189 Ветка препроцессора — #if WITH_WAITINGQUEUE_CHECK
190   Объявляет — const uint64 Index = (InState & StackMask);
191   Объявляет — const uint64 ActiveThreadCount = (InState & WaiterMask) >> WaiterShift;
192   Объявляет — const uint64 Signals = (InState & SignalMask) >> SignalShift;
193   Вызывает check(Signals == 0)
194   Вызывает check(ActiveThreadCount <= NodesArray.Num())
195   Вызывает check(Index == StackMask || Index < NodesArray.Num())
```

<a id="sym-1188393"></a>

## LowLevelTasks::Private::FWaitingQueue::CommitWait

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 199 · function

```
bool LowLevelTasks::Private::FWaitingQueue::CommitWait(FWaitEvent * Node,FOutOfWork & OutOfWork,int32 SpinCycles,int32 WaitCycles)
```

AST · строки 199–253

```
201 Объявляет — using namespace WaitingQueueImpl;
204 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_CommitWait)
206 Вызывает check((Node->Epoch & ~EpochMask) == 0)
207 Вызывает Node->State.store(EWaitState::NotSignaled, std::memory_order_relaxed)
209 Объявляет — uint64 LocalState = State.load(std::memory_order_relaxed);
211 Вызывает CheckState(LocalState, true)
212 Объявляет — uint64 NewState;
213 Если ((LocalState & SignalMask) != 0)
215   Вызывает WAITINGQUEUE_EVENT_SCOPE(CommitWait_TryConsume)
217   Записывает в NewState значение LocalState - WaiterInc - SignalInc + EpochInc
219 Иначе
221   Вызывает WAITINGQUEUE_EVENT_SCOPE(CommitWait_TryCommit)
223   Записывает в NewState значение ((LocalState & (WaiterMask | EpochMask)) - WaiterInc + EpochInc) | (Node - &NodesArray[0])
224   Вызывает Node->Next.store(LocalState & StackMask, std::memory_order_relaxed)
226 Вызывает CheckState(NewState)
227 Если (State.compare_exchange_weak(LocalState, NewState, std::memory_order_acq_rel, std::memory_order_relaxed))
229   Если ((LocalState & SignalMask) == 0)
231     Вызывает WAITINGQUEUE_EVENT_SCOPE(CommitWait_Success)
234   Иначе
236     Вызывает WAITINGQUEUE_EVENT_SCOPE(CommitWait_Aborted)
237     Вызывает OutOfWork.Stop()
238     Возвращает true
241 Иначе
243   Вызывает WAITINGQUEUE_EVENT_SCOPE(CommitWait_Backoff)
247   Возвращает false
251 Вызывает Park(Node, OutOfWork, SpinCycles, WaitCycles)
252 Возвращает true
```

<a id="sym-1188394"></a>

## LowLevelTasks::Private::FWaitingQueue::CancelWait

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 255 · function

```
bool LowLevelTasks::Private::FWaitingQueue::CancelWait(FWaitEvent * Node)
```

AST · строки 255–301

```
257 Объявляет — using namespace WaitingQueueImpl;
259 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_CancelWait)
260 Объявляет — uint64 LocalState = State.load(std::memory_order_relaxed);
261 Цикл — for (;;)
263   Объявляет — bool bConsumedSignal = false;
264   Вызывает CheckState(LocalState, true)
265   Объявляет — uint64_t NewState = LocalState - WaiterInc;
272   Если (((LocalState & WaiterMask) >> WaiterShift) == ((LocalState & SignalMask) >> SignalShift))
274     Вызывает WAITINGQUEUE_EVENT_SCOPE(Try_ConsumeSignal)
275     Обновляет NewState операцией -= с SignalInc
276     Записывает в bConsumedSignal значение true
278   Иначе
280     Вызывает WAITINGQUEUE_EVENT_SCOPE(Try_NoConsumeSignal)
281     Записывает в bConsumedSignal значение false
284   Вызывает CheckState(NewState)
285   Если (State.compare_exchange_weak(LocalState, NewState, std::memory_order_acq_rel, std::memory_order_relaxed))
287     Если (bConsumedSignal)
289       Вызывает WAITINGQUEUE_EVENT_SCOPE(Success_SignalConsumed)
292       Возвращает true
294     Иначе
296       Вызывает WAITINGQUEUE_EVENT_SCOPE(Success_NoSignalConsumed)
298     Возвращает false
```

<a id="sym-1188395"></a>

## LowLevelTasks::Private::FWaitingQueue::StartShutdown

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 303 · function

```
void LowLevelTasks::Private::FWaitingQueue::StartShutdown()
```

AST · строки 303–322

```
305 Объявляет — using namespace WaitingQueueImpl;
307 Записывает в bIsShuttingDown значение true
310 Вызывает NotifyInternal(NodesArray.Num())
314 Объявляет — uint64 LocalState = StandbyState;
315 Цикл с условием — while ((LocalState & StackMask) != StackMask)
317   Объявляет — FWaitEvent* Node = &NodesArray[LocalState & StackMask];
318   Вызывает Node->Event->Trigger()
319   Записывает в LocalState значение Node->Next
321 Записывает в StandbyState значение StackMask
```

<a id="sym-1188396"></a>

## LowLevelTasks::Private::FWaitingQueue::PrepareStandby

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 324 · function

```
void LowLevelTasks::Private::FWaitingQueue::PrepareStandby(FWaitEvent * Node)
```

AST · строки 324–332

```
329 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_PrepareStandby)
331 Записывает в Node->Epoch значение StandbyState
```

<a id="sym-1188397"></a>

## LowLevelTasks::Private::FWaitingQueue::ConditionalStandby

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 334 · function

```
void LowLevelTasks::Private::FWaitingQueue::ConditionalStandby(FWaitEvent * Node)
```

AST · строки 334–379

```
336 Объявляет — using namespace WaitingQueueImpl;
338 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_ConditionalStandby)
340 Если (bIsShuttingDown.load(std::memory_order_relaxed))
342   Завершает вызов без значения
345 Объявляет — uint64 LocalState = StandbyState;
346 Цикл с условием — while (GetActiveThreadCount(LocalState) > ThreadCount + Oversubscription.load(std::memory_order_relaxed))
348   Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_ConditionalStandby_Iteration)
350   Вызывает CheckStandbyState(LocalState)
352   Объявляет — const uint64 Waiters = (LocalState & WaiterMask) - WaiterInc;
353   Объявляет — const uint64 NewEpoch = (LocalState & EpochMask) + EpochInc;
354   Объявляет — const uint64 NewState = (Node - &NodesArray[0]) | NewEpoch | Waiters;
356   Вызывает Node->Next.store(LocalState & StackMask)
357   Вызывает Node->Event->Reset()
359   Вызывает CheckStandbyState(NewState)
360   Если (StandbyState.compare_exchange_weak(LocalState, NewState))
366     Если (bIsShuttingDown.load(std::memory_order_acquire))
368       Вызывает Node->Event->Trigger()
369       Завершает вызов без значения
371     Вызывает WAITINGQUEUE_EVENT_SCOPE(Standby)
372     Вызывает EnterWait(Node)
374   Иначе
376     Вызывает WAITINGQUEUE_EVENT_SCOPE(Standby_Fail)
```

<a id="sym-1188398"></a>

## LowLevelTasks::Private::FWaitingQueue::CommitStandby

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 381 · function

```
bool LowLevelTasks::Private::FWaitingQueue::CommitStandby(FWaitEvent * Node,FOutOfWork & OutOfWork)
```

AST · строки 381–422

```
383 Объявляет — using namespace WaitingQueueImpl;
386 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_CommitStandby)
388 Объявляет — uint64 LocalState = Node->Epoch;
389 Вызывает CheckStandbyState(LocalState)
391 Объявляет — const uint64 Waiters = (LocalState & WaiterMask) - WaiterInc;
392 Объявляет — const uint64 Epoch = (LocalState & EpochMask) + EpochInc;
393 Объявляет — const uint64 NewState = (Node - &NodesArray[0]) | Epoch | Waiters;
395 Вызывает Node->Next.store(LocalState & StackMask)
396 Вызывает Node->Event->Reset()
398 Вызывает CheckStandbyState(NewState)
399 Если (StandbyState.compare_exchange_strong(LocalState, NewState))
402   Если (bIsShuttingDown.load(std::memory_order_acquire))
404     Вызывает Node->Event->Trigger()
405     Вызывает OutOfWork.Stop()
406     Возвращает true
410 Иначе
412   Вызывает WAITINGQUEUE_EVENT_SCOPE(CommitStandby_Abort)
414   Записывает в Node->Epoch значение LocalState
415   Возвращает false
419 Вызывает OutOfWork.Stop()
420 Вызывает EnterWait(Node)
421 Возвращает true
```

<a id="sym-1188399"></a>

## LowLevelTasks::Private::FWaitingQueue::IncrementOversubscription

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 424 · function

```
void LowLevelTasks::Private::FWaitingQueue::IncrementOversubscription()
```

AST · строки 424–441

```
426 Объявляет — using namespace WaitingQueueImpl;
428 Если (++Oversubscription >= MaxThreadCount)
430   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWaitingQueue::OversubscriptionLimitReached)
431   Вызывает CSV_CUSTOM_STAT(Scheduler, OversubscriptionLimitReached, 1, ECsvCustomStatOp::Accumulate)
432   Вызывает OversubscriptionLimitReachedEvent.Broadcast()
440 Вызывает Notify()
```

<a id="sym-1188400"></a>

## LowLevelTasks::Private::FWaitingQueue::DecrementOversubscription

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 443 · function

```
void LowLevelTasks::Private::FWaitingQueue::DecrementOversubscription()
```

AST · строки 443–446

```
445 Операция — --Oversubscription
```

<a id="sym-1188401"></a>

## LowLevelTasks::Private::FWaitingQueue::TryStartNewThread

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 448 · function

```
bool LowLevelTasks::Private::FWaitingQueue::TryStartNewThread()
```

AST · строки 448–510

```
450 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_TryStartNewThread)
451 Объявляет — using namespace WaitingQueueImpl;
458 Объявляет — uint64 LocalState = StandbyState.fetch_add(EpochInc, std::memory_order_seq_cst) + EpochInc;
459 Цикл с условием — while (GetActiveThreadCount(LocalState) < MaxThreadCount && GetActiveThreadCount(LocalState) < ThreadCount + Oversubscription.load(std::memory_order_relaxed))
461   Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_TryStartNewThread_Iteration)
463   Вызывает CheckStandbyState(LocalState)
466   Объявляет — const uint64 NewEpoch = (LocalState & EpochMask) + EpochInc;
467   Объявляет — uint64 NewState = NewEpoch | (LocalState & WaiterMask) + WaiterInc;
468   Если ((LocalState & StackMask) != StackMask)
470     Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_TryStartNewThread_FoundNode)
471     Объявляет — FWaitEvent* Node = &NodesArray[LocalState & StackMask];
472     Объявляет — uint64 Next = Node->Next.load(std::memory_order_relaxed);
473     Обновляет NewState операцией |= с Next & StackMask
475   Иначе
477     Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_TryStartNewThread_Empty)
478     Обновляет NewState операцией |= с LocalState & StackMask
481   Вызывает CheckStandbyState(NewState)
482   Если (StandbyState.compare_exchange_weak(LocalState, NewState, std::memory_order_acq_rel, std::memory_order_relaxed))
484     Если ((LocalState & StackMask) != StackMask)
487       Вызывает WAITINGQUEUE_EVENT_SCOPE_ALWAYS(FWaitingQueue_SignalStandbyThread)
488       Вызывает CSV_SCOPED_TIMING_STAT(Scheduler, SignalStandbyThread)
489       Объявляет — FWaitEvent* Node = &NodesArray[LocalState & StackMask];
490       Вызывает Node->Event->Trigger()
491       Возвращает true
493     Иначе
493       Если (bIsShuttingDown.load(std::memory_order_relaxed) == false)
495         Вызывает CSV_SCOPED_TIMING_STAT(Scheduler, CreateThread)
496         Вызывает WAITINGQUEUE_EVENT_SCOPE_ALWAYS(FWaitingQueue_CreateThread)
497         Вызывает CreateThread()
498         Возвращает true
500       Иначе
502         Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_TryStartNewThread_Backoff)
503         Обновляет StandbyState операцией -= с WaiterInc
504         Возвращает false
509 Возвращает false
```

<a id="sym-1188402"></a>

## LowLevelTasks::Private::FWaitingQueue::NotifyInternal

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 512 · function

```
int32 LowLevelTasks::Private::FWaitingQueue::NotifyInternal(int32 Count)
```

AST · строки 512–598

```
514 Объявляет — using namespace WaitingQueueImpl;
516 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Notify)
518 Объявляет — int32 Notifications = 0;
519 Цикл с условием — while (Count > Notifications)
521   Объявляет — uint64 LocalState = State.load(std::memory_order_relaxed);
522   Цикл — for (;;)
524     Вызывает CheckState(LocalState)
525     Объявляет — const uint64 Waiters = (LocalState & WaiterMask) >> WaiterShift;
526     Объявляет — const uint64 Signals = (LocalState & SignalMask) >> SignalShift;
527     Объявляет — const uint64 NewEpoch = (LocalState & EpochMask) + EpochInc;
528     Объявляет — const bool bNotifyAll = Count >= NodesArray.Num();
530     Объявляет — uint64 NewState;
531     Если ((LocalState & StackMask) == StackMask && Waiters == Signals)
535       Вызывает WAITINGQUEUE_EVENT_SCOPE(TryNoMoreWaiter)
536       Записывает в NewState значение LocalState + EpochInc
538     Иначе
538       Если (bNotifyAll)
540         Вызывает WAITINGQUEUE_EVENT_SCOPE(TryUnblockAll)
542         Записывает в NewState значение (LocalState & WaiterMask) | (Waiters << SignalShift) | StackMask | NewEpoch
544       Иначе
544         Если (Signals < Waiters)
546           Вызывает WAITINGQUEUE_EVENT_SCOPE(TryAbortOnePreWait)
548           Записывает в NewState значение LocalState + SignalInc + EpochInc
550         Иначе
552           Вызывает WAITINGQUEUE_EVENT_SCOPE(TryUnparkOne)
554           Объявляет — FWaitEvent* Node = &NodesArray[LocalState & StackMask];
555           Объявляет — uint64 Next = Node->Next.load(std::memory_order_relaxed);
556           Записывает в NewState значение (LocalState & (WaiterMask | SignalMask)) | (Next & StackMask) | NewEpoch
558     Вызывает CheckState(NewState)
559     Если (State.compare_exchange_weak(LocalState, NewState, std::memory_order_acq_rel, std::memory_order_relaxed))
561       Если (!bNotifyAll && (Signals < Waiters))
563         Вызывает WAITINGQUEUE_EVENT_SCOPE(UnblockedPreWaitThread)
564         Операция — Notifications++
565         Выходит из ближайшего цикла или switch — break;
568       Если ((LocalState & StackMask) == StackMask)
570         Вызывает WAITINGQUEUE_EVENT_SCOPE(NoMoreWaiter)
571         Если (TryStartNewThread())
573           Операция — Notifications++
574           Выходит из ближайшего цикла или switch — break;
576         Возвращает Notifications
579       Объявляет — FWaitEvent* Node = &NodesArray[LocalState & StackMask];
580       Если (!bNotifyAll)
582         Вызывает WAITINGQUEUE_EVENT_SCOPE(UnparkOne)
583         Вызывает Node->Next.store(StackMask, std::memory_order_relaxed)
584         Обновляет Notifications операцией += с Unpark(Node)
585         Выходит из ближайшего цикла или switch — break;
587       Иначе
589         Вызывает WAITINGQUEUE_EVENT_SCOPE(UnparkAll)
590         Обновляет Notifications операцией += с (int32)Waiters
591         Возвращает Unpark(Node) + Notifications
597 Возвращает Notifications
```

<a id="sym-1188403"></a>

## LowLevelTasks::Private::FWaitingQueue::Park

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 600 · function

```
void LowLevelTasks::Private::FWaitingQueue::Park(FWaitEvent * Node,FOutOfWork & OutOfWork,int32 SpinCycles,int32 WaitCycles)
```

AST с фрагментами · строки 600–642

```
602 Объявляет — using namespace WaitingQueueImpl;
605 Операция — ON_SCOPE_EXIT { OutOfWork.Stop(); }
606 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Park)
612 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Park_Spin)
613 Цикл — for (int Spin = 0; Spin < SpinCycles; ++Spin)
615   Если (Node->State.load(std::memory_order_relaxed) == EWaitState::NotSignaled)
617     Вызывает FPlatformProcess::YieldCycles(WaitCycles)
619   Иначе
621     Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Park_Abort)
622     Завершает вызов без значения
627 Вызывает Node->Event->Reset()
628 Объявляет — EWaitState Target = EWaitState::NotSignaled;
629 Если (Node->State.compare_exchange_strong(Target, EWaitState::Waiting, std::memory_order_relaxed, std::memory_order_relaxed))
631   Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Park_Wait)
634 Иначе
636   Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Park_Abort)
637   Завершает вызов без значения
641 Вызывает EnterWait(Node)
```

<a id="sym-1188404"></a>

## LowLevelTasks::Private::FWaitingQueue::Unpark

Source/Runtime/Core/Private/Async/Fundamental/WaitingQueue.cpp, строка 644 · function

```
int32 LowLevelTasks::Private::FWaitingQueue::Unpark(FWaitEvent * Node)
```

AST · строки 644–673

```
646 Объявляет — using namespace WaitingQueueImpl;
648 Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Unpark)
650 Объявляет — int32 UnparkedCount = 0;
651 Цикл — for (FWaitEvent* Next; Node; Node = Next)
653   Объявляет — uint64 NextNode = Node->Next.load(std::memory_order_relaxed) & StackMask;
654   Записывает в Next значение NextNode == StackMask ? nullptr : &NodesArray[(int)NextNode]
656   Операция — UnparkedCount++
660   Если (Node->State.exchange(EWaitState::Signaled, std::memory_order_relaxed) == EWaitState::Waiting)
663     Вызывает WAITINGQUEUE_EVENT_SCOPE_ALWAYS(FWaitingQueue_Unpark_SignalWaitingThread)
664     Вызывает Node->Event->Trigger()
666   Иначе
668     Вызывает WAITINGQUEUE_EVENT_SCOPE(FWaitingQueue_Unpark_SignaledSpinningThread)
672 Возвращает UnparkedCount
```

<a id="sym-1188405"></a>

## UE::FInheritedContextExtensionData::GetEntries

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 41 · function

```
FEntry * UE::FInheritedContextExtensionData::GetEntries()
```

AST · строки 41–41

```
41 Возвращает reinterpret_cast<FEntry*>(this + 1)
```

<a id="sym-1188406"></a>

## UE::FInheritedContextExtensionData::GetEntries

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 42 · function

```
const FEntry * UE::FInheritedContextExtensionData::GetEntries() const
```

AST · строки 42–42

```
42 Возвращает reinterpret_cast<const FEntry*>(this + 1)
```

<a id="sym-1188407"></a>

## UE::FInheritedContextExtensionData::GetData

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 44 · function

```
void * UE::FInheritedContextExtensionData::GetData(int32 Index)
```

AST · строки 44–47

```
46 Возвращает reinterpret_cast<uint8*>(this) + DataBlockOffset + GetEntries()[Index].Offset
```

<a id="sym-1188408"></a>

## UE::FInheritedContextExtensionData::GetData

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 49 · function

```
const void * UE::FInheritedContextExtensionData::GetData(int32 Index) const
```

AST · строки 49–52

```
51 Возвращает reinterpret_cast<const uint8*>(this) + DataBlockOffset + GetEntries()[Index].Offset
```

<a id="sym-1188409"></a>

## UE::FInheritedContextExtensionData::Allocate

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 56 · function

```
FInheritedContextExtensionData * UE::FInheritedContextExtensionData::Allocate(const FInheritedContextExtension * const * Extensions,int32 Num)
```

AST · строки 56–97

```
58 Вызывает check(Num > 0)
61 Объявляет — uint32 DataSize = 0;
62 Объявляет — uint32 MaxDataAlign = 1;
63 Объявляет — TArray<uint32, TInlineAllocator<8>> Offsets;
64 Вызывает Offsets.SetNumUninitialized(Num)
66 Цикл — for (int32 i = 0; i < Num; ++i)
68   Записывает в DataSize значение Align(DataSize, Extensions[i]->Impl->DataAlign)
69   Записывает в Offsets[i] значение DataSize
70   Обновляет DataSize операцией += с Extensions[i]->Impl->DataSize
71   Записывает в MaxDataAlign значение FMath::Max(MaxDataAlign, Extensions[i]->Impl->DataAlign)
75 Объявляет — const uint32 HeaderAndEntries = static_cast<uint32>(sizeof(FInheritedContextExtensionData) + Num * sizeof(FEntry));
76 Объявляет — const uint32 BlockOffset = Align(HeaderAndEntries, MaxDataAlign);
77 Объявляет — const uint32 TotalSize = BlockOffset + DataSize;
78 Объявляет — const uint32 Alignment = FMath::Max(static_cast<uint32>(alignof(FInheritedContextExtensionData)), MaxDataAlign);
80 Объявляет — void* Memory = FMemory::Malloc(TotalSize, Alignment);
81 Объявляет — FInheritedContextExtensionData* Data = static_cast<FInheritedContextExtensionData*>(Memory);
82 Ветка препроцессора — #if DO_CHECK
83   Вызывает Data->RefCount.store(0, std::memory_order_relaxed)
85 Записывает в Data->NumEntries значение Num
86 Записывает в Data->DataBlockOffset значение BlockOffset
87 Записывает в Data->TotalAllocSize значение TotalSize
88 Записывает в Data->AllocAlignment значение Alignment
90 Объявляет — FEntry* Entries = Data->GetEntries();
91 Цикл — for (int32 i = 0; i < Num; ++i)
93   Операция — new (&Entries[i]) FEntry{*Extensions[i], Offsets[i]}
96 Возвращает Data
```

<a id="sym-1188410"></a>

## UE::FInheritedContextExtensionData::AllocateLike

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 101 · function

```
FInheritedContextExtensionData * UE::FInheritedContextExtensionData::AllocateLike(const FInheritedContextExtensionData * Source)
```

AST · строки 101–124

```
103 Объявляет — void* Memory = FMemory::Malloc(Source->TotalAllocSize, Source->AllocAlignment);
104 Объявляет — FInheritedContextExtensionData* Data = static_cast<FInheritedContextExtensionData*>(Memory);
107 Ветка препроцессора — #if DO_CHECK
108   Вызывает Data->RefCount.store(0, std::memory_order_relaxed)
110 Записывает в Data->NumEntries значение Source->NumEntries
111 Записывает в Data->DataBlockOffset значение Source->DataBlockOffset
112 Записывает в Data->TotalAllocSize значение Source->TotalAllocSize
113 Записывает в Data->AllocAlignment значение Source->AllocAlignment
116 Объявляет — const FEntry* SrcEntries = Source->GetEntries();
117 Объявляет — FEntry* DstEntries = Data->GetEntries();
118 Цикл — for (int32 i = 0; i < Data->NumEntries; ++i)
120   Операция — new (&DstEntries[i]) FEntry(SrcEntries[i])
123 Возвращает Data
```

<a id="sym-1188411"></a>

## UE::FInheritedContextExtensionData::DestroyAndFree

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 127 · function

```
void UE::FInheritedContextExtensionData::DestroyAndFree()
```

AST · строки 127–142

```
129 Ветка препроцессора — #if DO_CHECK
130   Вызывает check(RefCount.load(std::memory_order_relaxed) == 0)
132 Объявляет — FEntry* Entries = GetEntries();
133 Цикл — for (int32 i = 0; i < NumEntries; ++i)
135   Если (Entries[i].Ext.Impl->Destroy)
137     Вызывает Entries[i].Ext.Impl->Destroy(GetData(i), Entries[i].Ext.Impl->UserData)
139   Вызывает Entries[i].~FEntry()
141 Вызывает FMemory::Free(this)
```

<a id="sym-1188412"></a>

## UE::FInheritedContextExtensionScope::FInheritedContextExtensionScope

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 147 · function

```
UE::FInheritedContextExtensionScope::FInheritedContextExtensionScope(const FInheritedContextExtension & InExtension)
```

AST · строки 147–152

```
148 Инициализирует — : Extension(InExtension) , Next(GExtensionScopeHead)
151 Записывает в GExtensionScopeHead значение this
```

<a id="sym-1188413"></a>

## UE::FInheritedContextExtensionScope::~FInheritedContextExtensionScope

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 154 · function

```
UE::FInheritedContextExtensionScope::~FInheritedContextExtensionScope()
```

AST · строки 154–158

```
156 Вызывает checkf(GExtensionScopeHead == this, TEXT("FInheritedContextExtensionScope destroyed out of LIFO order"))
157 Записывает в GExtensionScopeHead значение Next
```

<a id="sym-1188414"></a>

## UE::FInheritedContextScope::FInheritedContextScope

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 162 · function

```
UE::FInheritedContextScope::FInheritedContextScope(TSharedPtr<const FAppTime> InAppTime,const FLLMActiveTagsCapture & InInheritedLLMTag,int32 InInheritedMemTag,uint32 InInheritedMetadataId,FInheritedContextExtensionData * InExtensionData)
```

AST · строки 162–220

```
174 Инициализирует — : PrevAppTime(FAppTime::Fork()) #if ENABLE_LOW_LEVEL_MEM_TRACKER , LLMScopes(InInheritedLLMTag) #endif #if (UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED) , MemScope(InInheritedMemTag) #endif #if (UE_TRACE_METADATA_ENABLED && UE_TRACE_ENABLED) , MetaScope(InInheritedMetadataId)
185 Вызывает FAppTime::Restore(MoveTemp(InAppTime))
188 Записывает в PrevPropagatedData значение GPropagatedExtensionData
190 Если (InExtensionData && InExtensionData->NumEntries > 0)
193   Записывает в ExtensionSavedState значение FInheritedContextExtensionData::AllocateLike(InExtensionData)
199   Объявляет — const FInheritedContextExtensionData::FEntry* Entries = InExtensionData->GetEntries();
200   Цикл — for (int32 i = InExtensionData->NumEntries - 1; i >= 0; --i)
202     Вызывает Entries[i].Ext.Impl->Apply( InExtensionData->GetData(i), ExtensionSavedState->GetData(i), Entries[i].Ext.Impl->UserData )
210 Ветка препроцессора — #if DO_CHECK
211   Если (InExtensionData)
213     Вызывает InExtensionData->RefCount.fetch_add(1, std::memory_order_relaxed)
219 Записывает в GPropagatedExtensionData значение InExtensionData
```

<a id="sym-1188415"></a>

## UE::FInheritedContextScope::~FInheritedContextScope

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 222 · function

```
UE::FInheritedContextScope::~FInheritedContextScope()
```

AST · строки 222–253

```
227 Если (ExtensionSavedState)
229   Объявляет — const FInheritedContextExtensionData::FEntry* Entries = ExtensionSavedState->GetEntries();
230   Цикл — for (int32 i = 0; i < ExtensionSavedState->NumEntries; ++i)
232     Вызывает Entries[i].Ext.Impl->Restore( ExtensionSavedState->GetData(i), Entries[i].Ext.Impl->UserData )
238   Вызывает ExtensionSavedState->DestroyAndFree()
241 Ветка препроцессора — #if DO_CHECK
242   Если (GPropagatedExtensionData)
244     Вызывает check(GPropagatedExtensionData->RefCount.load(std::memory_order_relaxed) > 0)
245     Вызывает GPropagatedExtensionData->RefCount.fetch_sub(1, std::memory_order_relaxed)
250 Записывает в GPropagatedExtensionData значение PrevPropagatedData
252 Вызывает FAppTime::Restore(MoveTemp(PrevAppTime))
```

<a id="sym-1188416"></a>

## UE::FInheritedContextBase::CaptureInheritedContext

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 257 · function

```
void UE::FInheritedContextBase::CaptureInheritedContext()
```

AST · строки 257–327

```
259 Записывает в AppTime значение FAppTime::Fork()
261 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
262   Вызывает InheritedLLMTags.CaptureActiveTagData()
265 Ветка препроцессора — #if UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED
266   Записывает в InheritedMemTag значение MemoryTrace_GetActiveTag()
269 Ветка препроцессора — #if UE_TRACE_METADATA_ENABLED && UE_TRACE_ENABLED
270   Записывает в InheritedMetadataId значение UE_TRACE_METADATA_SAVE_STACK()
275 Если (ExtensionData)
277   Вызывает ExtensionData->DestroyAndFree()
278   Записывает в ExtensionData значение nullptr
282 Если (GExtensionScopeHead || GPropagatedExtensionData)
284   Объявляет — TArray<const FInheritedContextExtension*, TInlineAllocator<8>> Extensions;
287   Цикл — for (FInheritedContextExtensionScope* Scope = GExtensionScopeHead; Scope; Scope = Scope->Next)
289     Вызывает Extensions.Add(&Scope->Extension)
296   Если (GPropagatedExtensionData)
298     Объявляет — const FInheritedContextExtensionData::FEntry* PropEntries = GPropagatedExtensionData->GetEntries();
299     Цикл — for (int32 i = 0; i < GPropagatedExtensionData->NumEntries; ++i)
301       Объявляет — const FInheritedContextExtension* Ext = &PropEntries[i].Ext;
302       Объявляет — bool bDuplicate = false;
303       Перебор — for (const FInheritedContextExtension* E : Extensions)
305         Если (E->Impl.Get() == Ext->Impl.Get())
307           Записывает в bDuplicate значение true
308           Выходит из ближайшего цикла или switch — break;
311       Если (!bDuplicate)
313         Вызывает Extensions.Add(Ext)
318   Если (Extensions.Num() > 0)
320     Записывает в ExtensionData значение FInheritedContextExtensionData::Allocate(Extensions.GetData(), Extensions.Num())
321     Цикл — for (int32 i = 0; i < Extensions.Num(); ++i)
323       Вызывает Extensions[i]->Impl->Capture(ExtensionData->GetData(i), Extensions[i]->Impl->UserData)
```

<a id="sym-1188417"></a>

## UE::FInheritedContextBase::~FInheritedContextBase

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 329 · function

```
UE::FInheritedContextBase::~FInheritedContextBase()
```

AST · строки 329–335

```
331 Если (ExtensionData)
333   Вызывает ExtensionData->DestroyAndFree()
```

<a id="sym-1188418"></a>

## UE::FInheritedContextBase::operator =

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 337 · function

```
FInheritedContextBase & UE::FInheritedContextBase::operator =(FInheritedContextBase && Other)
```

Границы Ctags · строки 337–359

```
339 Если (this != &Other)
341   Если (ExtensionData)
343     Вызывает ExtensionData->DestroyAndFree()
345   Записывает в AppTime значение MoveTemp(Other.AppTime)
346   Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
347     Записывает в InheritedLLMTags значение Other.InheritedLLMTags
349   Ветка препроцессора — #if UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED
350     Записывает в InheritedMemTag значение Other.InheritedMemTag
352   Ветка препроцессора — #if UE_TRACE_METADATA_ENABLED && UE_TRACE_ENABLED
353     Записывает в InheritedMetadataId значение Other.InheritedMetadataId
355   Записывает в ExtensionData значение Other.ExtensionData
356   Записывает в Other.ExtensionData значение nullptr
358 Возвращает *this
```

<a id="sym-1188419"></a>

## UE::FInheritedContextBase::RestoreInheritedContext

Source/Runtime/Core/Private/Async/InheritedContext.cpp, строка 362 · function

```
FInheritedContextScope UE::FInheritedContextBase::RestoreInheritedContext()
```

AST с фрагментами · строки 362–378

```
364 Возвращает FInheritedContextScope ( AppTime #if ENABLE_LOW_LEVEL_MEM_TRACKER , InheritedLLMTags #endif #if (UE_MEMORY_TAGS_TRACE_ENABLED && UE_TRACE_ENABLED) , InheritedMemTag #endif #if (UE_TRACE_METADATA_ENABLED && UE_TRACE_ENABLED) , InheritedMetadataId #endif , ExtensionData )
```

<a id="sym-1188420"></a>

## UE::FMutex::LockSlow

Source/Runtime/Core/Private/Async/Mutex.cpp, строка 16 · function

```
FORCENOINLINE void UE::FMutex::LockSlow()
```

AST · строки 16–19

```
18 Вызывает TIntrusiveMutex<FParams>::LockLoop(State)
```

<a id="sym-1188421"></a>

## UE::FMutex::WakeWaitingThread

Source/Runtime/Core/Private/Async/Mutex.cpp, строка 21 · function

```
FORCENOINLINE void UE::FMutex::WakeWaitingThread()
```

AST · строки 21–24

```
23 Вызывает TIntrusiveMutex<FParams>::WakeWaitingThread(State)
```

<a id="sym-1188422"></a>

## UE::ParkingLot::Private::LexToString

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 38 · function

```
const TCHAR * UE::ParkingLot::Private::LexToString(EExecutingFunction Function)
```

AST · строки 38–48

```
40 Выбор ветви — switch (Function)
42   Ветка default
43   Ветка EExecutingFunction::None
43     Возвращает TEXT("None")
44   Ветка EExecutingFunction::BeforeWait
44     Возвращает TEXT("BeforeWait")
45   Ветка EExecutingFunction::CanWait
45     Возвращает TEXT("CanWait")
46   Ветка EExecutingFunction::OnWakeState
46     Возвращает TEXT("OnWakeState")
```

<a id="sym-1188423"></a>

## UE::ParkingLot::Private::__anone17f65530108::Allocate

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 69 · function

```
UE_REWRITE void * UE::ParkingLot::Private::__anone17f65530108::Allocate(SIZE_T Size,uint32 Alignment)
```

Возвращает результат AnsiMalloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает AnsiMalloc(Size, Alignment)
```

<a id="sym-1188424"></a>

## UE::ParkingLot::Private::TObjectAllocator::Allocate

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 88 · function

```
void * UE::ParkingLot::Private::TObjectAllocator::Allocate()
```

AST · строки 88–96

```
90 Если (TUniqueLock Lock(FreeListMutex); void* Mem = FreeListHead)
92   Записывает в FreeListHead значение *(void**)Mem
93   Возвращает Mem
95 Возвращает ParkingLotPermanentAllocator->Allocate(sizeof(ObjectType), alignof(ObjectType))
```

<a id="sym-1188425"></a>

## UE::ParkingLot::Private::TObjectAllocator::Free

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 98 · function

```
void UE::ParkingLot::Private::TObjectAllocator::Free(void * Mem)
```

AST · строки 98–104

```
100 Объявляет — TUniqueLock Lock(FreeListMutex);
101 Объявляет — void* Next = FreeListHead;
102 Записывает в *(void**)Mem значение Next
103 Записывает в FreeListHead значение Mem
```

<a id="sym-1188426"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 144 · prototype

```
UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::ForAnyElementType()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188427"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::MoveToEmpty

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 146 · function

```
void UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::MoveToEmpty(ForAnyElementType & Other)
```

AST · строки 146–150

```
148 Записывает в Data значение Other.Data
149 Записывает в Other.Data значение nullptr
```

<a id="sym-1188428"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 152 · function

```
void UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement)
```

AST · строки 152–167

```
154 Если (NewMax)
156   Объявляет — FScriptContainerElement* const OldData = Data;
157   Записывает в Data значение (FScriptContainerElement*)ParkingLotScratchAllocator->Allocate(NewMax * NumBytesPerElement, AlignmentOfElement)
158   Если (OldData && CurrentNum > 0)
160     Вызывает FMemory::Memcpy(Data, OldData, CurrentNum * NumBytesPerElement)
163 Иначе
165   Записывает в Data значение nullptr
```

<a id="sym-1188429"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 169 · function

```
SizeType UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, /*bAllowQuantize*/ false, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, /*bAllowQuantize*/ false, AlignmentOfElement)
```

<a id="sym-1188430"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 174 · function

```
SizeType UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, /*bAllowQuantize*/ false, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, /*bAllowQuantize*/ false, AlignmentOfElement)
```

<a id="sym-1188431"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 179 · function

```
SizeType UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SIZE_T NumBytesPerElement,uint32 AlignmentOfElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, /*bAllowQuantize*/ false, AlignmentOfElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, /*bAllowQuantize*/ false, AlignmentOfElement)
```

<a id="sym-1188432"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 184 · function

```
SIZE_T UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SIZE_T NumBytesPerElement) const
```

AST · строки 184–187

```
186 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1188433"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::GetAllocation

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 189 · function

```
FScriptContainerElement * UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 189–189

```
189 Возвращает Data
```

<a id="sym-1188434"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::HasAllocation

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 190 · function

```
bool UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::HasAllocation() const
```

AST · строки 190–190

```
190 Возвращает !!Data
```

<a id="sym-1188435"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 192 · function

```
SizeType UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 192–192

```
192 Возвращает 0
```

<a id="sym-1188436"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::ForAnyElementType

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 195 · prototype

```
UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::ForAnyElementType(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188437"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::operator =

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 196 · prototype

```
ForAnyElementType & UE::ParkingLot::Private::FScratchAllocator::ForAnyElementType::operator =(const ForAnyElementType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188438"></a>

## UE::ParkingLot::Private::FScratchAllocator::ForElementType::GetAllocation

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 205 · function

```
ElementType * UE::ParkingLot::Private::FScratchAllocator::ForElementType::GetAllocation() const
```

AST · строки 205–208

```
207 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1188439"></a>

## UE::ParkingLot::Private::__anone17f65530508::AddRef

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 214 · function

```
void UE::ParkingLot::Private::__anone17f65530508::AddRef()
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1188440"></a>

## UE::ParkingLot::Private::__anone17f65530508::Release

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 215 · function

```
void UE::ParkingLot::Private::__anone17f65530508::Release()
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1188441"></a>

## UE::ParkingLot::Private::FThread::AddRef

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 247 · function

```
void UE::ParkingLot::Private::FThread::AddRef()
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1188442"></a>

## UE::ParkingLot::Private::FThread::Release

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 252 · function

```
void UE::ParkingLot::Private::FThread::Release()
```

AST · строки 252–259

```
254 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
256   Вызывает this->~FThread()
257   Вызывает Allocator.Free(this)
```

<a id="sym-1188443"></a>

## UE::ParkingLot::Private::FThread::New

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 261 · function

```
FThread * UE::ParkingLot::Private::FThread::New()
```

AST · строки 261–264

```
263 Возвращает new(Allocator.Allocate()) FThread
```

<a id="sym-1188444"></a>

## UE::ParkingLot::Private::FThread::FThread

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 267 · prototype

```
UE::ParkingLot::Private::FThread::FThread()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188445"></a>

## UE::ParkingLot::Private::FThread::~FThread

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 268 · prototype

```
UE::ParkingLot::Private::FThread::~FThread()
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188446"></a>

## UE::ParkingLot::Private::FThread::FThread

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 270 · prototype

```
UE::ParkingLot::Private::FThread::FThread(const FThread &)
```

Явное объявление · строки 270–270

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1188447"></a>

## UE::ParkingLot::Private::FThread::operator =

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 271 · prototype

```
FThread & UE::ParkingLot::Private::FThread::operator =(const FThread &)
```

Явное объявление · строки 271–271

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1188448"></a>

## UE::ParkingLot::Private::FThreadLocalData::Get

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 281 · function

```
TRefCountPtr<FThread> UE::ParkingLot::Private::FThreadLocalData::Get()
```

AST · строки 281–295

```
283 Объявляет — static thread_local FThreadLocalData ThreadLocalData;
284 Объявляет — FThreadLocalData& LocalThreadLocalData = ThreadLocalData;
285 Если (LIKELY(LocalThreadLocalData.Thread))
287   Возвращает LocalThreadLocalData.Thread
289 Если (LocalThreadLocalData.bDestroyed)
291   Возвращает FThread::New()
293 Записывает в LocalThreadLocalData.Thread значение FThread::New()
294 Возвращает LocalThreadLocalData.Thread
```

<a id="sym-1188449"></a>

## UE::ParkingLot::Private::FThreadLocalData::FThreadLocalData

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 303 · prototype

```
UE::ParkingLot::Private::FThreadLocalData::FThreadLocalData()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188496)

<a id="sym-1188450"></a>

## UE::ParkingLot::Private::FThreadLocalData::~FThreadLocalData

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 304 · prototype

```
UE::ParkingLot::Private::FThreadLocalData::~FThreadLocalData()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188497)

<a id="sym-1188451"></a>

## UE::ParkingLot::Private::FThreadLocalData::FThreadLocalData

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 306 · prototype

```
UE::ParkingLot::Private::FThreadLocalData::FThreadLocalData(const FThreadLocalData &)
```

Явное объявление · строки 306–306

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1188452"></a>

## UE::ParkingLot::Private::FThreadLocalData::operator =

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 307 · prototype

```
FThreadLocalData & UE::ParkingLot::Private::FThreadLocalData::operator =(const FThreadLocalData &)
```

Явное объявление · строки 307–307

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1188453"></a>

## UE::ParkingLot::Private::FBucket::Create

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 329 · function

```
FBucket * UE::ParkingLot::Private::FBucket::Create()
```

AST · строки 329–332

```
331 Возвращает new(Allocator.Allocate()) FBucket
```

<a id="sym-1188454"></a>

## UE::ParkingLot::Private::FBucket::Destroy

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 334 · function

```
void UE::ParkingLot::Private::FBucket::Destroy(FBucket * Bucket)
```

AST · строки 334–338

```
336 Вызывает Bucket->~FBucket()
337 Вызывает Allocator.Free(Bucket)
```

<a id="sym-1188455"></a>

## UE::ParkingLot::Private::FBucket::LockDynamic

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 340 · function

```
TDynamicUniqueLock<FWordMutex> UE::ParkingLot::Private::FBucket::LockDynamic()
```

Возвращает результат TDynamicUniqueLock с аргументами Mutex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает TDynamicUniqueLock(Mutex)
```

<a id="sym-1188456"></a>

## UE::ParkingLot::Private::FBucket::Lock

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 342 · function

```
void UE::ParkingLot::Private::FBucket::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–342

```
342 Вызывает Mutex.Lock()
```

<a id="sym-1188457"></a>

## UE::ParkingLot::Private::FBucket::Unlock

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 343 · function

```
void UE::ParkingLot::Private::FBucket::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–343

```
343 Вызывает Mutex.Unlock()
```

<a id="sym-1188458"></a>

## UE::ParkingLot::Private::FBucket::IsEmpty

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 345 · function

```
bool UE::ParkingLot::Private::FBucket::IsEmpty() const
```

Возвращает результат применения оператора ! к Head.

AST · строки 345–345

```
345 Возвращает !Head
```

<a id="sym-1188459"></a>

## UE::ParkingLot::Private::FBucket::Enqueue

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 347 · prototype

```
void UE::ParkingLot::Private::FBucket::Enqueue(FThread * Thread)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188466)

<a id="sym-1188460"></a>

## UE::ParkingLot::Private::FBucket::Dequeue

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 348 · prototype

```
FThread * UE::ParkingLot::Private::FBucket::Dequeue()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188467)

<a id="sym-1188461"></a>

## UE::ParkingLot::Private::FBucket::DequeueIf

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 359 · prototype

```
void UE::ParkingLot::Private::FBucket::DequeueIf(VisitorType && Visitor)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188468)

Комментарий исходника

```
Dequeues threads based on a visitor.

Visitor signature is EQueueAction (FThread&).
Visitor is called for every thread in the bucket, from head to tail.
Threads are dequeued if the returned action contains Remove.
Visiting stops if the returned action contains Stop.
```

<a id="sym-1188462"></a>

## UE::ParkingLot::Private::FBucket::FBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 362 · prototype

```
UE::ParkingLot::Private::FBucket::FBucket()
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188463"></a>

## UE::ParkingLot::Private::FBucket::~FBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 363 · prototype

```
UE::ParkingLot::Private::FBucket::~FBucket()
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188464"></a>

## UE::ParkingLot::Private::FBucket::FBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 365 · prototype

```
UE::ParkingLot::Private::FBucket::FBucket(const FBucket &)
```

Явное объявление · строки 365–365

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1188465"></a>

## UE::ParkingLot::Private::FBucket::operator =

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 366 · prototype

```
FBucket & UE::ParkingLot::Private::FBucket::operator =(const FBucket &)
```

Явное объявление · строки 366–366

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1188466"></a>

## UE::ParkingLot::Private::FBucket::Enqueue

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 377 · function

```
void UE::ParkingLot::Private::FBucket::Enqueue(FThread * Thread)
```

AST · строки 377–391

```
379 Вызывает checkSlow(Thread)
380 Вызывает checkSlow(!Thread->Next)
381 Если (Tail)
383   Записывает в Tail->Next значение Thread
384   Записывает в Tail значение Thread
386 Иначе
388   Записывает в Head значение Thread
389   Записывает в Tail значение Thread
```

<a id="sym-1188467"></a>

## UE::ParkingLot::Private::FBucket::Dequeue

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 393 · function

```
FThread * UE::ParkingLot::Private::FBucket::Dequeue()
```

AST · строки 393–406

```
395 Объявляет — FThread* Thread = Head;
396 Если (Thread)
398   Записывает в Head значение Thread->Next
399   Записывает в Thread->Next значение nullptr
400   Если (Tail == Thread)
402     Записывает в Tail значение nullptr
405 Возвращает Thread
```

<a id="sym-1188468"></a>

## UE::ParkingLot::Private::FBucket::DequeueIf

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 409 · function

```
void UE::ParkingLot::Private::FBucket::DequeueIf(VisitorType && Visitor)
```

AST · строки 409–441

```
411 Объявляет — FThread** Next = &Head;
412 Объявляет — FThread* Prev = nullptr;
413 Цикл с условием — while (FThread* Thread = *Next)
415   Выбор ветви — switch (Visitor(Thread))
417     Ветка EQueueAction::Stop
418       Завершает вызов без значения
419     Ветка EQueueAction::Continue
420       Записывает в Prev значение Thread
421       Записывает в Next значение &Thread->Next
422       Выходит из ближайшего цикла или switch — break;
423     Ветка EQueueAction::RemoveAndStop
424       Если (Tail == Thread)
426         Записывает в Tail значение Prev
428       Записывает в *Next значение Thread->Next
429       Записывает в Thread->Next значение nullptr
430       Завершает вызов без значения
431     Ветка EQueueAction::RemoveAndContinue
432       Если (Tail == Thread)
434         Записывает в Tail значение Prev
436       Записывает в *Next значение Thread->Next
437       Записывает в Thread->Next значение nullptr
438       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1188469"></a>

## UE::ParkingLot::Private::FTable::FindOrCreateBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 461 · prototype

```
FBucket & UE::ParkingLot::Private::FTable::FindOrCreateBucket(const void * Address,TDynamicUniqueLock<FWordMutex> & OutLock)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188483)

Комментарий исходника

```
Find or create, and lock, the bucket for the memory address.
```

<a id="sym-1188470"></a>

## UE::ParkingLot::Private::FTable::FindBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 464 · prototype

```
FBucket * UE::ParkingLot::Private::FTable::FindBucket(const void * Address,TDynamicUniqueLock<FWordMutex> & OutLock)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188485)

Комментарий исходника

```
Find and lock the bucket for the memory address. Returns null if the bucket was not created.
```

<a id="sym-1188471"></a>

## UE::ParkingLot::Private::FTable::Reserve

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 467 · prototype

```
void UE::ParkingLot::Private::FTable::Reserve(uint32 ThreadCount)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188490)

Комментарий исходника

```
Reserve memory for the table to handle at least ThreadCount waiting threads.
```

<a id="sym-1188472"></a>

## UE::ParkingLot::Private::FTable::CreateOrGet

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 471 · prototype

```
FTable & UE::ParkingLot::Private::FTable::CreateOrGet()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188487)

Комментарий исходника

```
Returns the current global table, creating it if it does not exist.
```

<a id="sym-1188473"></a>

## UE::ParkingLot::Private::FTable::Create

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 474 · prototype

```
FTable & UE::ParkingLot::Private::FTable::Create(uint32 Size)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188488)

Комментарий исходника

```
Create a new table with the specified bucket count.
```

<a id="sym-1188474"></a>

## UE::ParkingLot::Private::FTable::Destroy

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 476 · prototype

```
void UE::ParkingLot::Private::FTable::Destroy(FTable & Table)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188489)

Комментарий исходника

```
Destroy a table. Must not be called on any table that has been globally visible.
```

<a id="sym-1188475"></a>

## UE::ParkingLot::Private::FTable::TryLock

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 479 · prototype

```
bool UE::ParkingLot::Private::FTable::TryLock(FTable & Table,TArray<FBucket *,FScratchAllocator> & OutBuckets)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188492)

Комментарий исходника

```
Try to lock the whole table by locking every one of its buckets.
```

<a id="sym-1188476"></a>

## UE::ParkingLot::Private::FTable::Unlock

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 481 · prototype

```
void UE::ParkingLot::Private::FTable::Unlock(TConstArrayView<FBucket * > LockedBuckets)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188494)

Комментарий исходника

```
Unlock an array of buckets that was filled by TryLock.
```

<a id="sym-1188477"></a>

## UE::ParkingLot::Private::FTable::HashAddress

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 484 · prototype

```
uint32 UE::ParkingLot::Private::FTable::HashAddress(const void * Address)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188495)

Комментарий исходника

```
Calculate a 32-bit hash from the memory address.
```

<a id="sym-1188478"></a>

## UE::ParkingLot::Private::FTable::FTable

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 490 · prototype

```
UE::ParkingLot::Private::FTable::FTable()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188479"></a>

## UE::ParkingLot::Private::FTable::~FTable

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 491 · prototype

```
UE::ParkingLot::Private::FTable::~FTable()
```

Явное объявление · строки 491–491

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188480"></a>

## UE::ParkingLot::Private::FTable::FTable

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 493 · prototype

```
UE::ParkingLot::Private::FTable::FTable(const FTable &)
```

Явное объявление · строки 493–493

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1188481"></a>

## UE::ParkingLot::Private::FTable::operator =

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 494 · prototype

```
FTable & UE::ParkingLot::Private::FTable::operator =(const FTable &)
```

Явное объявление · строки 494–494

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1188482"></a>

## UE::ParkingLot::Private::FTable::FindOrCreateBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 498 · prototype

```
FBucket & UE::ParkingLot::Private::FTable::FindOrCreateBucket(uint32 Index,AllocatorType && BucketAllocator)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188486)

Комментарий исходника

```
Find or create the bucket at the index.
```

<a id="sym-1188483"></a>

## UE::ParkingLot::Private::FTable::FindOrCreateBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 504 · function

```
FBucket & UE::ParkingLot::Private::FTable::FindOrCreateBucket(const void * Address,TDynamicUniqueLock<FWordMutex> & OutLock)
```

Границы Ctags · строки 504–523

```
506 Объявляет — const uint32 Hash = HashAddress(Address);
508 Цикл — for (;;)
510   Объявляет — FTable& Table = CreateOrGet();
511   Объявляет — const uint32 Index = Hash % Table.BucketCount;
512   Объявляет — FBucket& Bucket = Table.FindOrCreateBucket(Index, [] { return FBucket::Create(); });
513   Записывает в OutLock значение Bucket.LockDynamic()
515   Если (LIKELY(&Table == GlobalTable.load(std::memory_order_acquire)))
517     Возвращает Bucket
521   Вызывает OutLock.Unlock()
```

<a id="sym-1188484"></a>

## UE::ParkingLot::Private::FTable::FindOrCreateBucket::__anone17f65530802

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 512 · function

```
UE::ParkingLot::Private::FTable::FindOrCreateBucket::__anone17f65530802
```

Лямбда AST · строки 512–512

```
512 Захват лямбды — []
512 Возвращает FBucket::Create()
```

<a id="sym-1188485"></a>

## UE::ParkingLot::Private::FTable::FindBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 525 · function

```
FBucket * UE::ParkingLot::Private::FTable::FindBucket(const void * Address,TDynamicUniqueLock<FWordMutex> & OutLock)
```

AST · строки 525–550

```
527 Объявляет — const uint32 Hash = HashAddress(Address);
529 Цикл — for (;;)
531   Если (FTable* Table = GlobalTable.load(std::memory_order_acquire))
533     Объявляет — const uint32 Index = Hash % Table->BucketCount;
534     Если (FBucket* Bucket = Table->Buckets[Index].load(std::memory_order_acquire))
536       Записывает в OutLock значение Bucket->LockDynamic()
538       Если (LIKELY(Table == GlobalTable.load(std::memory_order_acquire)))
540         Возвращает Bucket
544       Записывает в OutLock значение {}
545       Переходит к следующей итерации — continue;
548   Возвращает nullptr
```

<a id="sym-1188486"></a>

## UE::ParkingLot::Private::FTable::FindOrCreateBucket

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 553 · function

```
FBucket & UE::ParkingLot::Private::FTable::FindOrCreateBucket(uint32 Index,AllocatorType && BucketAllocator)
```

Границы Ctags · строки 553–571

```
555 Объявляет — std::atomic<FBucket*>& BucketPtr = Buckets[Index];
556 Объявляет — FBucket* Bucket = BucketPtr.load(std::memory_order_acquire);
557 Если (UNLIKELY(!Bucket))
559   Объявляет — FBucket* NewBucket = BucketAllocator();
560   Если (BucketPtr.compare_exchange_strong(Bucket, NewBucket, std::memory_order_release, std::memory_order_acquire))
562     Записывает в Bucket значение NewBucket
564   Иначе
566     Вызывает FBucket::Destroy(NewBucket)
568   Вызывает checkSlow(Bucket)
570 Возвращает *Bucket
```

<a id="sym-1188487"></a>

## UE::ParkingLot::Private::FTable::CreateOrGet

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 573 · function

```
FTable & UE::ParkingLot::Private::FTable::CreateOrGet()
```

Границы Ctags · строки 573–590

```
575 Если (FTable* Table = GlobalTable.load(std::memory_order_acquire); LIKELY(Table))
577   Возвращает *Table
580 Объявляет — TUniqueLock Lock(CreateMutex);
581 Если (FTable* Table = GlobalTable.load(std::memory_order_acquire))
583   Возвращает *Table
586 Объявляет — FTable& NewTable = Create(MinSize);
587 Объявляет — FTable* CompareTable = GlobalTable.exchange(&NewTable, std::memory_order_release);
588 Вызывает checkSlow(!CompareTable)
589 Возвращает NewTable
```

<a id="sym-1188488"></a>

## UE::ParkingLot::Private::FTable::Create

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 592 · function

```
FTable & UE::ParkingLot::Private::FTable::Create(const uint32 Size)
```

Границы Ctags · строки 592–600

```
594 Объявляет — const SIZE_T MemorySize = sizeof(FTable) + sizeof(std::atomic<FBucket*>) * SIZE_T(Size);
595 Объявляет — void* const Memory = ParkingLotPermanentAllocator->Allocate(MemorySize, alignof(FTable));
596 Вызывает FMemory::Memzero(Memory, MemorySize)
597 Объявляет — FTable& Table = *new(Memory) FTable;
598 Записывает в Table.BucketCount значение Size
599 Возвращает Table
```

<a id="sym-1188489"></a>

## UE::ParkingLot::Private::FTable::Destroy

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 602 · function

```
void UE::ParkingLot::Private::FTable::Destroy(FTable & Table)
```

AST · строки 602–605

```
604 Вызывает Table.~FTable()
```

<a id="sym-1188490"></a>

## UE::ParkingLot::Private::FTable::Reserve

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 607 · function

```
void UE::ParkingLot::Private::FTable::Reserve(const uint32 ThreadCount)
```

AST · строки 607–675

```
610 Объявляет — TRefCountPtr ScratchAllocatorRef(&ParkingLotScratchAllocator);
612 Объявляет — const uint32 TargetBucketCount = FMath::RoundUpToPowerOfTwo(ThreadCount);
613 Объявляет — TArray<FBucket*, FScratchAllocator> ExistingBuckets;
615 Цикл — for (;;)
617   Объявляет — FTable& ExistingTable = CreateOrGet();
619   Если (LIKELY(ExistingTable.BucketCount >= TargetBucketCount))
623     Завершает вызов без значения
626   Если (!TryLock(ExistingTable, ExistingBuckets))
628     Переходит к следующей итерации — continue;
633   Объявляет — TArray<FThread*, TInlineAllocator<128, FScratchAllocator>> Threads;
634   Перебор — for (FBucket* Bucket : ExistingBuckets)
636     Цикл с условием — while (FThread* Thread = Bucket->Dequeue())
638       Вызывает Threads.Add(Thread)
642   Объявляет — FTable& NewTable = Create(TargetBucketCount);
645   Объявляет — TArray<FBucket*, FScratchAllocator> AvailableBuckets = ExistingBuckets;
646   Объявляет — const auto AllocateBucket = [&AvailableBuckets]() -> FBucket* { return !AvailableBuckets.IsEmpty() ? AvailableBuckets.Pop(EAllowShrinking::No) : FBucket::Create(); };
652   Перебор — for (FThread* Thread : Threads)
654     Объявляет — const uint32 Hash = HashAddress(Thread->WaitAddress.load(std::memory_order_relaxed));
655     Объявляет — const uint32 Index = Hash % NewTable.BucketCount;
656     Объявляет — FBucket& Bucket = NewTable.FindOrCreateBucket(Index, AllocateBucket);
657     Вызывает Bucket.Enqueue(Thread)
661   Цикл — for (uint32 Index = 0; !AvailableBuckets.IsEmpty() && Index < NewTable.BucketCount; ++Index)
663     Вызывает NewTable.FindOrCreateBucket(Index, AllocateBucket)
665   Вызывает checkSlow(AvailableBuckets.IsEmpty())
668   Объявляет — FTable* CompareTable = GlobalTable.exchange(&NewTable, std::memory_order_release);
669   Вызывает checkSlow(CompareTable == &ExistingTable)
672   Вызывает Unlock(ExistingBuckets)
673   Завершает вызов без значения
```

<a id="sym-1188491"></a>

## UE::ParkingLot::Private::FTable::Reserve::__anone17f65530902

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 647 · function

```
FBucket * UE::ParkingLot::Private::FTable::Reserve::__anone17f65530902()
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — [&AvailableBuckets]
648 Возвращает !AvailableBuckets.IsEmpty() ? AvailableBuckets.Pop(EAllowShrinking::No) : FBucket::Create()
```

<a id="sym-1188492"></a>

## UE::ParkingLot::Private::FTable::TryLock

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 677 · function

```
bool UE::ParkingLot::Private::FTable::TryLock(FTable & Table,TArray<FBucket *,FScratchAllocator> & OutBuckets)
```

AST · строки 677–704

```
679 Вызывает OutBuckets.Reset(Table.BucketCount)
682 Цикл — for (uint32 Index = 0; Index < Table.BucketCount; ++Index)
684   Вызывает OutBuckets.Add(&Table.FindOrCreateBucket(Index, [] { return FBucket::Create(); }))
688 Вызывает Algo::Sort(OutBuckets)
689 Перебор — for (FBucket* Bucket : OutBuckets)
691   Вызывает Bucket->Lock()
695 Если (&Table == GlobalTable)
697   Возвращает true
701 Вызывает Unlock(OutBuckets)
702 Вызывает OutBuckets.Reset()
703 Возвращает false
```

<a id="sym-1188493"></a>

## UE::ParkingLot::Private::FTable::TryLock::__anone17f65530a02

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 684 · function

```
UE::ParkingLot::Private::FTable::TryLock::__anone17f65530a02
```

Лямбда AST · строки 684–684

```
684 Захват лямбды — []
684 Возвращает FBucket::Create()
```

<a id="sym-1188494"></a>

## UE::ParkingLot::Private::FTable::Unlock

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 706 · function

```
void UE::ParkingLot::Private::FTable::Unlock(TConstArrayView<FBucket * > LockedBuckets)
```

AST · строки 706–712

```
708 Перебор — for (FBucket* Bucket : LockedBuckets)
710   Вызывает Bucket->Unlock()
```

<a id="sym-1188495"></a>

## UE::ParkingLot::Private::FTable::HashAddress

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 714 · function

```
uint32 UE::ParkingLot::Private::FTable::HashAddress(const void * Address)
```

AST · строки 714–721

```
716 Объявляет — constexpr uint64 A = 0xdc2b17dc9d2fbc29;
717 Объявляет — constexpr uint64 B = 0xcb1014192cb2c5fc;
718 Объявляет — constexpr uint64 C = 0x5b12db9242bd7ce7;
719 Объявляет — const UPTRINT Value = UPTRINT(Address);
720 Возвращает uint32(((A * (Value >> 32)) + (B * (Value & 0xffffffff)) + C) >> 32)
```

<a id="sym-1188496"></a>

## UE::ParkingLot::Private::FThreadLocalData::FThreadLocalData

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 725 · function

```
UE::ParkingLot::Private::FThreadLocalData::FThreadLocalData()
```

AST · строки 725–728

```
727 Вызывает FTable::Reserve(ThreadCount.fetch_add(1, std::memory_order_relaxed) + 1)
```

<a id="sym-1188497"></a>

## UE::ParkingLot::Private::FThreadLocalData::~FThreadLocalData

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 730 · function

```
UE::ParkingLot::Private::FThreadLocalData::~FThreadLocalData()
```

AST · строки 730–735

```
732 Вызывает ThreadCount.fetch_sub(1, std::memory_order_relaxed)
733 Вызывает Thread.SafeRelease()
734 Записывает в bDestroyed значение true
```

<a id="sym-1188498"></a>

## UE::ParkingLot::Private::Wait

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 740 · function

```
UE_AUTORTFM_NOAUTORTFM FWaitState UE::ParkingLot::Private::Wait(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext)
```

AST · строки 740–790

```
742 Объявляет — using namespace Private;
746 Вызывает checkf(ParkingLotExecutingFunction == EExecutingFunction::None, TEXT("Detected a re-entrant call into ParkingLot from within a %s callback."), LexToString(ParkingLotExecutingFunction))
749 Объявляет — TRefCountPtr<FThread> Self = FThreadLocalData::Get();
751 Вызывает checkfSlow(!Self->WaitAddress.load(std::memory_order_relaxed), TEXT("WaitAddress must be null. This can happen if Wait is called by BeforeWait."))
752 Вызывает checkfSlow(Self->WakeToken == 0, TEXT("WakeToken must be 0. This is an error in ParkingLot."))
754 Объявляет — FWaitState State;
758 Объявляет — TDynamicUniqueLock<FWordMutex> BucketLock;
759 Объявляет — FBucket& Bucket = FTable::FindOrCreateBucket(Address, BucketLock);
760 Если (CanWait)
762   Объявляет — TGuardValue GuardActive(ParkingLotExecutingFunction, EExecutingFunction::CanWait);
763   Если (!CanWait(CanWaitContext))
765     Возвращает State
768 Записывает в State.bDidWait значение true
769 Вызывает Self->WaitAddress.store(Address, std::memory_order_relaxed)
770 Вызывает Self->Event.Reset()
771 Вызывает Bucket.Enqueue(&*Self)
775 Если (BeforeWait)
777   Объявляет — TGuardValue GuardActive(ParkingLotExecutingFunction, EExecutingFunction::BeforeWait);
778   Вызывает BeforeWait(BeforeWaitContext)
782 Вызывает Self->Event.Wait()
785 Вызывает checkSlow(!Self->WaitAddress.load(std::memory_order_relaxed))
786 Записывает в State.bDidWake значение true
787 Записывает в State.WakeToken значение Self->WakeToken
788 Записывает в Self->WakeToken значение 0
789 Возвращает State
```

<a id="sym-1188499"></a>

## UE::ParkingLot::Private::TimedWait

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 792 · function

```
FWaitState UE::ParkingLot::Private::TimedWait(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext,void (* WaitOnEvent)(void *,FPlatformManualResetEvent &),void * WaitOnEventContext)
```

AST · строки 792–880

```
801 Объявляет — using namespace Private;
805 Вызывает checkf(ParkingLotExecutingFunction == EExecutingFunction::None, TEXT("Detected a re-entrant call into ParkingLot from within a %s callback."), LexToString(ParkingLotExecutingFunction))
808 Объявляет — TRefCountPtr<FThread> Self = FThreadLocalData::Get();
810 Вызывает checkfSlow(!Self->WaitAddress.load(std::memory_order_relaxed), TEXT("WaitAddress must be null. This can happen if Wait is called by BeforeWait."))
811 Вызывает checkfSlow(Self->WakeToken == 0, TEXT("WakeToken must be 0. This is an error in ParkingLot."))
813 Объявляет — FWaitState State;
817 Объявляет — TDynamicUniqueLock<FWordMutex> BucketLock;
818 Объявляет — FBucket& Bucket = FTable::FindOrCreateBucket(Address, BucketLock);
819 Если (CanWait)
821   Объявляет — TGuardValue GuardActive(ParkingLotExecutingFunction, EExecutingFunction::CanWait);
822   Если (!CanWait(CanWaitContext))
824     Возвращает State
827 Записывает в State.bDidWait значение true
828 Вызывает Self->WaitAddress.store(Address, std::memory_order_relaxed)
829 Вызывает Self->Event.Reset()
830 Вызывает Bucket.Enqueue(&*Self)
834 Если (BeforeWait)
836   Объявляет — TGuardValue GuardActive(ParkingLotExecutingFunction, EExecutingFunction::BeforeWait);
837   Вызывает BeforeWait(BeforeWaitContext)
841 Вызывает WaitOnEvent(WaitOnEventContext, Self->Event)
844 Если (!Self->WaitAddress.load(std::memory_order_relaxed))
846   Записывает в State.bDidWake значение true
847   Записывает в State.WakeToken значение Self->WakeToken
848   Записывает в Self->WakeToken значение 0
849   Возвращает State
854 Объявляет — bool bDequeued = false;
855 Если (TDynamicUniqueLock<FWordMutex> BucketLock; FBucket* Bucket = FTable::FindBucket(Address, BucketLock))
857   Вызывает Bucket->DequeueIf([Self = &*Self, &bDequeued](FThread* Thread) { if (Thread == Self) { bDequeued = true; Thread->WaitAddress.store(nullptr, std::memory_order_relaxed); return EQueueAction::RemoveAndStop; } return EQueueAction::Continue; })
871 Если (!bDequeued)
873   Вызывает Self->Event.Wait()
874   Записывает в State.bDidWake значение true
875   Записывает в State.WakeToken значение Self->WakeToken
876   Записывает в Self->WakeToken значение 0
879 Возвращает State
```

<a id="sym-1188500"></a>

## UE::ParkingLot::Private::TimedWait::__anone17f65530b02

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 858 · function

```
UE::ParkingLot::Private::TimedWait::__anone17f65530b02(FThread* Thread)
```

Лямбда AST · строки 858–866

```
857 Захват лямбды — [Self = &*Self, &bDequeued]
859 Если (Thread == Self)
861   Записывает в bDequeued значение true
862   Вызывает Thread->WaitAddress.store(nullptr, std::memory_order_relaxed)
863   Возвращает EQueueAction::RemoveAndStop
865 Возвращает EQueueAction::Continue
```

<a id="sym-1188501"></a>

## UE::ParkingLot::Private::WaitForTime

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 882 · function

```
void UE::ParkingLot::Private::WaitForTime(void * WaitTime,FPlatformManualResetEvent & Event)
```

AST · строки 882–885

```
884 Вызывает Event.WaitFor(*(FMonotonicTimeSpan*)WaitTime)
```

<a id="sym-1188502"></a>

## UE::ParkingLot::Private::WaitFor

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 888 · function

```
UE_AUTORTFM_NOAUTORTFM FWaitState UE::ParkingLot::Private::WaitFor(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext,FMonotonicTimeSpan WaitTime)
```

AST · строки 888–892

```
890 Вызывает check(!WaitTime.IsNaN())
891 Возвращает TimedWait(Address, CanWait, CanWaitContext, BeforeWait, BeforeWaitContext, WaitForTime, &WaitTime)
```

<a id="sym-1188503"></a>

## UE::ParkingLot::Private::WaitUntilTime

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 894 · function

```
void UE::ParkingLot::Private::WaitUntilTime(void * WaitTime,FPlatformManualResetEvent & Event)
```

AST · строки 894–897

```
896 Вызывает Event.WaitUntil(*(FMonotonicTimePoint*)WaitTime)
```

<a id="sym-1188504"></a>

## UE::ParkingLot::Private::WaitUntil

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 900 · function

```
UE_AUTORTFM_NOAUTORTFM FWaitState UE::ParkingLot::Private::WaitUntil(const void * Address,bool (* CanWait)(void *),void * CanWaitContext,void (* BeforeWait)(void *),void * BeforeWaitContext,FMonotonicTimePoint WaitTime)
```

AST · строки 900–904

```
902 Вызывает check(!WaitTime.IsNaN())
903 Возвращает TimedWait(Address, CanWait, CanWaitContext, BeforeWait, BeforeWaitContext, WaitUntilTime, &WaitTime)
```

<a id="sym-1188505"></a>

## UE::ParkingLot::Private::WakeOne

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 907 · function

```
UE_AUTORTFM_NOAUTORTFM void UE::ParkingLot::Private::WakeOne(const void * Address,uint64 (* OnWakeState)(void *,FWakeState),void * OnWakeStateContext)
```

AST · строки 907–944

```
909 Объявляет — using namespace Private;
913 Вызывает checkf(ParkingLotExecutingFunction <= EExecutingFunction::BeforeWait, TEXT("Detected a re-entrant call into ParkingLot from within a %s callback."), LexToString(ParkingLotExecutingFunction))
916 Объявляет — TRefCountPtr<FThread> WakeThread;
917 Объявляет — uint64 WakeToken = 0;
920 Объявляет — TDynamicUniqueLock<FWordMutex> BucketLock;
921 Объявляет — FBucket& Bucket = FTable::FindOrCreateBucket(Address, BucketLock);
922 Вызывает Bucket.DequeueIf([Address, &WakeThread](FThread* Thread) { if (Thread->WaitAddress.load(std::memory_order_relaxed) == Address) { WakeThread = Thread; return EQueueAction::RemoveAndStop; } return EQueueAction::Continue; })
931 Объявляет — TGuardValue GuardActive(ParkingLotExecutingFunction, EExecutingFunction::OnWakeState);
932 Объявляет — FWakeState WakeState;
933 Записывает в WakeState.bDidWake значение !!WakeThread
934 Записывает в WakeState.bHasWaitingThreads значение !Bucket.IsEmpty()
935 Записывает в WakeToken значение OnWakeState ? OnWakeState(OnWakeStateContext, WakeState) : 0
938 Если (WakeThread)
940   Записывает в WakeThread->WakeToken значение WakeToken
941   Вызывает WakeThread->WaitAddress.store(nullptr, std::memory_order_relaxed)
942   Вызывает WakeThread->Event.Notify()
```

<a id="sym-1188506"></a>

## UE::ParkingLot::Private::WakeOne::__anone17f65530c02

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 923 · function

```
UE::ParkingLot::Private::WakeOne::__anone17f65530c02(FThread* Thread)
```

Лямбда AST · строки 923–930

```
922 Захват лямбды — [Address, &WakeThread]
924 Если (Thread->WaitAddress.load(std::memory_order_relaxed) == Address)
926   Записывает в WakeThread значение Thread
927   Возвращает EQueueAction::RemoveAndStop
929 Возвращает EQueueAction::Continue
```

<a id="sym-1188507"></a>

## UE::ParkingLot::Private::CopyWakeState

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 946 · function

```
uint64 UE::ParkingLot::Private::CopyWakeState(void * OutState,FWakeState State)
```

AST · строки 946–950

```
948 Записывает в *(FWakeState*)OutState значение State
949 Возвращает 0
```

<a id="sym-1188508"></a>

## UE::ParkingLot::WakeOne

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 957 · function

```
FWakeState UE::ParkingLot::WakeOne(const void * Address)
```

AST · строки 957–962

```
959 Объявляет — FWakeState OutState;
960 Вызывает Private::WakeOne(Address, Private::CopyWakeState, &OutState)
961 Возвращает OutState
```

<a id="sym-1188509"></a>

## UE::ParkingLot::WakeMultiple

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 965 · function

```
UE_AUTORTFM_NOAUTORTFM uint32 UE::ParkingLot::WakeMultiple(const void * const Address,const uint32 WakeCount)
```

AST · строки 965–998

```
967 Объявляет — using namespace Private;
971 Вызывает checkf(ParkingLotExecutingFunction <= EExecutingFunction::BeforeWait, TEXT("Detected a re-entrant call into ParkingLot from within a %s callback."), LexToString(ParkingLotExecutingFunction))
975 Объявляет — TRefCountPtr ScratchAllocatorRef(&ParkingLotScratchAllocator);
976 Объявляет — TArray<TRefCountPtr<FThread>, TInlineAllocator<128, FScratchAllocator>> WakeThreads;
978 Если (TDynamicUniqueLock<FWordMutex> BucketLock; FBucket* Bucket = FTable::FindBucket(Address, BucketLock))
980   Вызывает Bucket->DequeueIf([Address, &WakeThreads, WakeCount](FThread* Thread) { if (Thread->WaitAddress.load(std::memory_order_relaxed) == Address) { const uint32 Count = uint32(WakeThreads.Add(Thread) + 1); return Count == WakeCount ? EQueueAction::RemoveAndStop : EQueueAction::RemoveAndContinue; } return EQueueAction::Continue; })
991 Перебор — for (FThread* WakeThread : WakeThreads)
993   Вызывает WakeThread->WaitAddress.store(nullptr, std::memory_order_relaxed)
994   Вызывает WakeThread->Event.Notify()
997 Возвращает uint32(WakeThreads.Num())
```

<a id="sym-1188510"></a>

## UE::ParkingLot::WakeMultiple::__anone17f65530d02

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 981 · function

```
UE::ParkingLot::WakeMultiple::__anone17f65530d02(FThread* Thread)
```

Лямбда AST · строки 981–988

```
980 Захват лямбды — [Address, &WakeThreads, WakeCount]
982 Если (Thread->WaitAddress.load(std::memory_order_relaxed) == Address)
984   Объявляет — const uint32 Count = uint32(WakeThreads.Add(Thread) + 1);
985   Возвращает Count == WakeCount ? EQueueAction::RemoveAndStop : EQueueAction::RemoveAndContinue
987 Возвращает EQueueAction::Continue
```

<a id="sym-1188511"></a>

## UE::ParkingLot::WakeAll

Source/Runtime/Core/Private/Async/ParkingLot.cpp, строка 1000 · function

```
uint32 UE::ParkingLot::WakeAll(const void * Address)
```

Возвращает результат WakeMultiple с аргументами Address, MAX_uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает WakeMultiple(Address, MAX_uint32)
```

<a id="sym-1188512"></a>

## UE::FRecursiveMutex::IsLockedByCurrentThread

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 13 · function

```
bool UE::FRecursiveMutex::IsLockedByCurrentThread() const
```

AST · строки 13–19

```
15 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(RecursiveMutex)
17 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
18 Возвращает ThreadId.load(std::memory_order_relaxed) == CurrentThreadId
```

<a id="sym-1188513"></a>

## UE::FRecursiveMutex::TryLock

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 21 · function

```
bool UE::FRecursiveMutex::TryLock()
```

AST · строки 21–48

```
23 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(RecursiveMutex)
25 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
26 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
30 Если (LIKELY(!(CurrentState & LockCountMask)))
32   Если (LIKELY(State.compare_exchange_strong(CurrentState, CurrentState | (1 << LockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
34     Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == 0)
35     Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
36     Возвращает true
41 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
43   Вызывает State.fetch_add(1 << LockCountShift, std::memory_order_relaxed)
44   Возвращает true
47 Возвращает false
```

<a id="sym-1188514"></a>

## UE::FRecursiveMutex::Lock

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 50 · function

```
void UE::FRecursiveMutex::Lock()
```

AST · строки 50–77

```
52 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(RecursiveMutex)
54 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
55 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
59 Если (LIKELY(!(CurrentState & LockCountMask)))
61   Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState | (1 << LockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
63     Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == 0)
64     Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
65     Завершает вызов без значения
70 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
72   Вызывает State.fetch_add(1 << LockCountShift, std::memory_order_relaxed)
73   Завершает вызов без значения
76 Вызывает LockSlow(CurrentState, CurrentThreadId)
```

<a id="sym-1188515"></a>

## UE::FRecursiveMutex::LockSlow

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 79 · function

```
FORCENOINLINE void UE::FRecursiveMutex::LockSlow(uint32 CurrentState,const uint32 CurrentThreadId)
```

AST · строки 79–125

```
81 Объявляет — constexpr int32 SpinLimit = 40;
82 Объявляет — int32 SpinCount = 0;
83 Цикл — for (;;)
87   Если (LIKELY(!(CurrentState & LockCountMask)))
89     Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState | (1 << LockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
91       Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == 0)
92       Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
93       Завершает вызов без значения
95     Переходит к следующей итерации — continue;
99   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag) && SpinCount < SpinLimit))
101     Вызывает FPlatformProcess::Yield()
102     Операция — ++SpinCount
103     Записывает в CurrentState значение State.load(std::memory_order_relaxed)
104     Переходит к следующей итерации — continue;
108   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag)))
110     Если (UNLIKELY(!State.compare_exchange_weak(CurrentState, CurrentState | MayHaveWaitingLockFlag, std::memory_order_relaxed)))
112       Переходит к следующей итерации — continue;
114     Обновляет CurrentState операцией |= с MayHaveWaitingLockFlag
119   Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope _(false);
122   Вызывает ParkingLot::Wait(&State, [this, CurrentState] { return State.load(std::memory_order_relaxed) == CurrentState; }, nullptr)
123   Записывает в CurrentState значение State.load(std::memory_order_relaxed)
```

<a id="sym-1188516"></a>

## UE::FRecursiveMutex::LockSlow::__anon0b8685630102

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 122 · function

```
UE::FRecursiveMutex::LockSlow::__anon0b8685630102
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this, CurrentState]
122 Возвращает State.load(std::memory_order_relaxed) == CurrentState
```

<a id="sym-1188517"></a>

## UE::FRecursiveMutex::Unlock

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 127 · function

```
void UE::FRecursiveMutex::Unlock()
```

AST · строки 127–154

```
129 Вызывает UE_AUTORTFM_REPORT_HAZARD_IF_CLOSED(RecursiveMutex)
131 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
132 Вызывает checkSlow(CurrentState & LockCountMask)
133 Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == FPlatformTLS::GetCurrentThreadId())
135 Если (LIKELY((CurrentState & LockCountMask) == (1 << LockCountShift)))
138   Вызывает ThreadId.store(0, std::memory_order_relaxed)
141   Объявляет — const uint32 LastState = State.fetch_sub(1 << LockCountShift, std::memory_order_release);
144   Если (UNLIKELY(LastState & MayHaveWaitingLockFlag))
146     Вызывает WakeWaitingThread()
149 Иначе
152   Вызывает State.fetch_sub(1 << LockCountShift, std::memory_order_relaxed)
```

<a id="sym-1188518"></a>

## UE::FRecursiveMutex::WakeWaitingThread

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 156 · function

```
FORCENOINLINE void UE::FRecursiveMutex::WakeWaitingThread()
```

AST · строки 156–166

```
158 Вызывает ParkingLot::WakeOne(&State, [this](ParkingLot::FWakeState WakeState) -> uint64 { if (!WakeState.bHasWaitingThreads) { State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed); } return 0; })
```

<a id="sym-1188519"></a>

## UE::FRecursiveMutex::WakeWaitingThread::__anon0b8685630202

Source/Runtime/Core/Private/Async/RecursiveMutex.cpp, строка 159 · function

```
uint64 UE::FRecursiveMutex::WakeWaitingThread::__anon0b8685630202(ParkingLot::FWakeState WakeState)
```

Лямбда AST · строки 159–165

```
158 Захват лямбды — [this]
160 Если (!WakeState.bHasWaitingThreads)
162   Вызывает State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed)
164 Возвращает 0
```

<a id="sym-1188520"></a>

## UE::FRecursiveWordMutex::IsLockedByCurrentThread

Source/Runtime/Core/Private/Async/RecursiveWordMutex.cpp, строка 9 · function

```
bool UE::FRecursiveWordMutex::IsLockedByCurrentThread() const
```

AST · строки 9–13

```
11 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
12 Возвращает ThreadId.load(std::memory_order_relaxed) == CurrentThreadId
```

<a id="sym-1188521"></a>

## UE::FRecursiveWordMutex::TryLock

Source/Runtime/Core/Private/Async/RecursiveWordMutex.cpp, строка 15 · function

```
bool UE::FRecursiveWordMutex::TryLock()
```

AST · строки 15–29

```
17 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
18 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
20   Операция — ++RecursionCount
21   Возвращает true
23 Иначе
23   Если (Mutex.TryLock())
25     Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
26     Возвращает true
28 Возвращает false
```

<a id="sym-1188522"></a>

## UE::FRecursiveWordMutex::Lock

Source/Runtime/Core/Private/Async/RecursiveWordMutex.cpp, строка 31 · function

```
void UE::FRecursiveWordMutex::Lock()
```

AST · строки 31–43

```
33 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
34 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
36   Операция — ++RecursionCount
38 Иначе
40   Вызывает Mutex.Lock()
41   Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
```

<a id="sym-1188523"></a>

## UE::FRecursiveWordMutex::Unlock

Source/Runtime/Core/Private/Async/RecursiveWordMutex.cpp, строка 45 · function

```
void UE::FRecursiveWordMutex::Unlock()
```

AST · строки 45–56

```
47 Если (RecursionCount > 0)
49   Операция — --RecursionCount
51 Иначе
53   Вызывает ThreadId.store(0, std::memory_order_relaxed)
54   Вызывает Mutex.Unlock()
```

<a id="sym-1188524"></a>

## UE::FSharedMutex::FParams::GetWaitAddress

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 19 · function

```
const void * UE::FSharedMutex::FParams::GetWaitAddress(const std::atomic<uint32> & State)
```

Применяет унарный оператор & к State и возвращает результат.

AST · строки 19–22

```
21 Возвращает &State
```

<a id="sym-1188525"></a>

## UE::FSharedMutex::GetSharedLockAddress

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 25 · function

```
const void * UE::FSharedMutex::GetSharedLockAddress() const
```

AST · строки 25–30

```
29 Возвращает (const uint8*)&State + 1
```

<a id="sym-1188526"></a>

## UE::FSharedMutex::LockSlow

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 32 · function

```
void UE::FSharedMutex::LockSlow()
```

AST · строки 32–35

```
34 Вызывает TIntrusiveMutex<FParams>::LockLoop(State)
```

<a id="sym-1188527"></a>

## UE::FSharedMutex::LockSharedSlow

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 37 · function

```
void UE::FSharedMutex::LockSharedSlow()
```

AST · строки 37–83

```
39 Объявляет — constexpr int32 SpinLimit = 40;
40 Объявляет — int32 SpinCount = 0;
41 Цикл — for (uint32 CurrentState = State.load(std::memory_order_relaxed);;)
44   Если (LIKELY(!(CurrentState & (IsLockedFlag | MayHaveWaitingLockFlag))))
46     Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState + (1 << SharedLockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
48       Завершает вызов без значения
50     Переходит к следующей итерации — continue;
54   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag) && SpinCount < SpinLimit))
56     Вызывает FPlatformProcess::Yield()
57     Операция — ++SpinCount
58     Записывает в CurrentState значение State.load(std::memory_order_relaxed)
59     Переходит к следующей итерации — continue;
63   Если (LIKELY(!(CurrentState & MayHaveWaitingSharedLockFlag)))
65     Если (UNLIKELY(!State.compare_exchange_weak(CurrentState, CurrentState | MayHaveWaitingSharedLockFlag, std::memory_order_relaxed)))
67       Переходит к следующей итерации — continue;
69     Обновляет CurrentState операцией |= с MayHaveWaitingSharedLockFlag
74   Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope _(false);
77   Вызывает ParkingLot::Wait(GetSharedLockAddress(), [this, CurrentState] { return State.load(std::memory_order_relaxed) == CurrentState; }, nullptr)
81   Записывает в CurrentState значение State.load(std::memory_order_relaxed)
```

<a id="sym-1188528"></a>

## UE::FSharedMutex::LockSharedSlow::__anond26a92c20102

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 78 · function

```
UE::FSharedMutex::LockSharedSlow::__anond26a92c20102
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this, CurrentState]
79 Возвращает State.load(std::memory_order_relaxed) == CurrentState
```

<a id="sym-1188529"></a>

## UE::FSharedMutex::WakeWaitingThread

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 85 · function

```
FORCENOINLINE void UE::FSharedMutex::WakeWaitingThread()
```

AST · строки 85–88

```
87 Вызывает TIntrusiveMutex<FParams>::WakeWaitingThread(State)
```

<a id="sym-1188530"></a>

## UE::FSharedMutex::WakeWaitingThreads

Source/Runtime/Core/Private/Async/SharedMutex.cpp, строка 90 · function

```
FORCENOINLINE void UE::FSharedMutex::WakeWaitingThreads(uint32 LastState)
```

AST · строки 90–117

```
92 Если (LastState & MayHaveWaitingLockFlag)
95   Если (TIntrusiveMutex<FParams>::TryWakeWaitingThread(State))
97     Завершает вызов без значения
102   Если (!(LastState & MayHaveWaitingSharedLockFlag))
104     Записывает в LastState значение State.load(std::memory_order_relaxed)
108 Если (LastState & MayHaveWaitingSharedLockFlag)
112   Если (State.fetch_and(~MayHaveWaitingSharedLockFlag, std::memory_order_relaxed) & MayHaveWaitingSharedLockFlag)
114     Вызывает ParkingLot::WakeAll(GetSharedLockAddress())
```

<a id="sym-1188531"></a>

## UE::Core::Private::FSharedRecursiveMutexStack::FSharedRecursiveMutexStack

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 15 · prototype

```
UE::Core::Private::FSharedRecursiveMutexStack::FSharedRecursiveMutexStack()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1188532"></a>

## UE::Core::Private::FSharedRecursiveMutexStack::~FSharedRecursiveMutexStack

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 17 · function

```
UE::Core::Private::FSharedRecursiveMutexStack::~FSharedRecursiveMutexStack()
```

AST · строки 17–21

```
19 Вызывает checkf(!Top, TEXT("Thread %u destroyed while holding a shared lock on the FSharedRecursiveMutex at 0x%p."), FPlatformTLS::GetCurrentThreadId(), Top->OwnedMutex)
```

<a id="sym-1188533"></a>

## UE::Core::Private::FSharedRecursiveMutexLink::Owns

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 28 · function

```
bool UE::Core::Private::FSharedRecursiveMutexLink::Owns(const FSharedRecursiveMutex * Mutex)
```

AST · строки 28–38

```
30 Цикл — for (FSharedRecursiveMutexLink* It = ThreadLocalSharedLocks.Top; It; It = It->Next)
32   Если (It->OwnedMutex == Mutex)
34     Возвращает true
37 Возвращает false
```

<a id="sym-1188534"></a>

## UE::Core::Private::FSharedRecursiveMutexLink::Push

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 40 · function

```
void UE::Core::Private::FSharedRecursiveMutexLink::Push(const FSharedRecursiveMutex * Mutex)
```

AST · строки 40–46

```
42 Вызывает checkSlow(!OwnedMutex && !Next)
43 Записывает в OwnedMutex значение Mutex
44 Записывает в Next значение ThreadLocalSharedLocks.Top
45 Записывает в ThreadLocalSharedLocks.Top значение this
```

<a id="sym-1188535"></a>

## UE::Core::Private::FSharedRecursiveMutexLink::Pop

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 48 · function

```
void UE::Core::Private::FSharedRecursiveMutexLink::Pop()
```

AST · строки 48–61

```
50 Вызывает checkSlow(OwnedMutex)
51 Цикл — for (FSharedRecursiveMutexLink** Link = &ThreadLocalSharedLocks.Top; *Link; Link = &(*Link)->Next)
53   Если ((*Link) == this)
55     Записывает в *Link значение Next
56     Записывает в OwnedMutex значение nullptr
57     Записывает в Next значение nullptr
58     Завершает вызов без значения
```

<a id="sym-1188536"></a>

## UE::FSharedRecursiveMutex::GetLockAddress

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 68 · function

```
const void * UE::FSharedRecursiveMutex::GetLockAddress() const
```

Применяет унарный оператор & к State и возвращает результат.

AST · строки 68–71

```
70 Возвращает &State
```

<a id="sym-1188537"></a>

## UE::FSharedRecursiveMutex::GetSharedLockAddress

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 73 · function

```
const void * UE::FSharedRecursiveMutex::GetSharedLockAddress() const
```

AST · строки 73–78

```
77 Возвращает (const uint8*)&State + 1
```

<a id="sym-1188538"></a>

## UE::FSharedRecursiveMutex::IsLockedByCurrentThread

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 80 · function

```
bool UE::FSharedRecursiveMutex::IsLockedByCurrentThread() const
```

AST · строки 80–84

```
82 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
83 Возвращает ThreadId.load(std::memory_order_relaxed) == CurrentThreadId
```

<a id="sym-1188539"></a>

## UE::FSharedRecursiveMutex::TryLock

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 86 · function

```
bool UE::FSharedRecursiveMutex::TryLock()
```

AST · строки 86–112

```
88 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
89 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
93 Если (LIKELY(!(CurrentState & (LockCountMask | SharedLockCountMask))))
95   Если (LIKELY(State.compare_exchange_strong(CurrentState, CurrentState | (1 << LockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
97     Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == 0)
98     Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
99     Возвращает true
104 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
106   Вызывает checkSlow((CurrentState & LockCountMask) != LockCountMask)
107   Вызывает State.fetch_add(1 << LockCountShift, std::memory_order_relaxed)
108   Возвращает true
111 Возвращает false
```

<a id="sym-1188540"></a>

## UE::FSharedRecursiveMutex::Lock

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 114 · function

```
void UE::FSharedRecursiveMutex::Lock()
```

AST · строки 114–140

```
116 Объявляет — const uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
117 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
121 Если (LIKELY(!(CurrentState & (LockCountMask | SharedLockCountMask))))
123   Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState | (1 << LockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
125     Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == 0)
126     Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
127     Завершает вызов без значения
132 Если (ThreadId.load(std::memory_order_relaxed) == CurrentThreadId)
134   Вызывает checkSlow((CurrentState & LockCountMask) != LockCountMask)
135   Вызывает State.fetch_add(1 << LockCountShift, std::memory_order_relaxed)
136   Завершает вызов без значения
139 Вызывает LockSlow(CurrentState, CurrentThreadId)
```

<a id="sym-1188541"></a>

## UE::FSharedRecursiveMutex::LockSlow

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 142 · function

```
FORCENOINLINE void UE::FSharedRecursiveMutex::LockSlow(uint32 CurrentState,const uint32 CurrentThreadId)
```

AST · строки 142–191

```
144 Объявляет — constexpr int32 SpinLimit = 40;
145 Объявляет — int32 SpinCount = 0;
146 Цикл — for (;;)
150   Если (LIKELY(!(CurrentState & (LockCountMask | SharedLockCountMask))))
152     Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState | (1 << LockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
154       Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == 0)
155       Вызывает ThreadId.store(CurrentThreadId, std::memory_order_relaxed)
156       Завершает вызов без значения
158     Переходит к следующей итерации — continue;
162   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag) && SpinCount < SpinLimit))
164     Вызывает FPlatformProcess::Yield()
165     Операция — ++SpinCount
166     Записывает в CurrentState значение State.load(std::memory_order_relaxed)
167     Переходит к следующей итерации — continue;
171   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag)))
173     Если (UNLIKELY(!State.compare_exchange_weak(CurrentState, CurrentState | MayHaveWaitingLockFlag, std::memory_order_relaxed)))
175       Переходит к следующей итерации — continue;
177     Обновляет CurrentState операцией |= с MayHaveWaitingLockFlag
182   Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope _(false);
185   Вызывает ParkingLot::Wait(GetLockAddress(), [this, CurrentState] { return State.load(std::memory_order_relaxed) == CurrentState; }, nullptr)
189   Записывает в CurrentState значение State.load(std::memory_order_relaxed)
```

<a id="sym-1188542"></a>

## UE::FSharedRecursiveMutex::LockSlow::__anon11d05a1a0102

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 186 · function

```
UE::FSharedRecursiveMutex::LockSlow::__anon11d05a1a0102
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this, CurrentState]
187 Возвращает State.load(std::memory_order_relaxed) == CurrentState
```

<a id="sym-1188543"></a>

## UE::FSharedRecursiveMutex::Unlock

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 193 · function

```
void UE::FSharedRecursiveMutex::Unlock()
```

AST · строки 193–218

```
195 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
196 Вызывает checkSlow(CurrentState & LockCountMask)
197 Вызывает checkSlow(ThreadId.load(std::memory_order_relaxed) == FPlatformTLS::GetCurrentThreadId())
199 Если (LIKELY((CurrentState & LockCountMask) == (1 << LockCountShift)))
202   Вызывает ThreadId.store(0, std::memory_order_relaxed)
205   Объявляет — uint32 LastState = State.fetch_sub(1 << LockCountShift, std::memory_order_release);
208   Если (UNLIKELY(LastState & (MayHaveWaitingLockFlag | MayHaveWaitingSharedLockFlag)))
210     Вызывает WakeWaitingThreads(LastState)
213 Иначе
216   Вызывает State.fetch_sub(1 << LockCountShift, std::memory_order_relaxed)
```

<a id="sym-1188544"></a>

## UE::FSharedRecursiveMutex::TryLockShared

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 220 · function

```
bool UE::FSharedRecursiveMutex::TryLockShared(Core::Private::FSharedRecursiveMutexLink & Link)
```

AST · строки 220–245

```
222 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
224 Если ((CurrentState & SharedLockCountMask) && Core::Private::FSharedRecursiveMutexLink::Owns(this))
226   Объявляет — [[maybe_unused]] uint32 LastState = State.fetch_add(1 << SharedLockCountShift, std::memory_order_relaxed);
227   Вызывает checkSlow((LastState & SharedLockCountMask) != SharedLockCountMask)
228   Вызывает Link.Push(this)
229   Возвращает true
232 Иначе
234   Цикл с условием — while (!(CurrentState & (LockCountMask | MayHaveWaitingLockFlag)))
236     Вызывает checkSlow((CurrentState & SharedLockCountMask) != SharedLockCountMask)
237     Если (State.compare_exchange_weak(CurrentState, CurrentState + (1 << SharedLockCountShift), std::memory_order_acquire, std::memory_order_relaxed))
239       Вызывает Link.Push(this)
240       Возвращает true
244 Возвращает false
```

<a id="sym-1188545"></a>

## UE::FSharedRecursiveMutex::LockShared

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 247 · function

```
void UE::FSharedRecursiveMutex::LockShared(Core::Private::FSharedRecursiveMutexLink & Link)
```

AST · строки 247–269

```
249 Объявляет — uint32 CurrentState = State.load(std::memory_order_relaxed);
251 Если ((CurrentState & SharedLockCountMask) && Core::Private::FSharedRecursiveMutexLink::Owns(this))
253   Объявляет — [[maybe_unused]] uint32 LastState = State.fetch_add(1 << SharedLockCountShift, std::memory_order_relaxed);
254   Вызывает checkSlow((LastState & SharedLockCountMask) != SharedLockCountMask)
255   Вызывает Link.Push(this)
256   Завершает вызов без значения
259 Иначе
259   Если (!(CurrentState & (LockCountMask | MayHaveWaitingLockFlag)))
261     Вызывает checkSlow((CurrentState & SharedLockCountMask) != SharedLockCountMask)
262     Если (State.compare_exchange_weak(CurrentState, CurrentState + (1 << SharedLockCountShift), std::memory_order_acquire, std::memory_order_relaxed))
264       Вызывает Link.Push(this)
265       Завершает вызов без значения
268 Вызывает LockSharedSlow(Link)
```

<a id="sym-1188546"></a>

## UE::FSharedRecursiveMutex::LockSharedSlow

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 271 · function

```
FORCENOINLINE void UE::FSharedRecursiveMutex::LockSharedSlow(Core::Private::FSharedRecursiveMutexLink & Link)
```

AST · строки 271–319

```
273 Объявляет — constexpr int32 SpinLimit = 40;
274 Объявляет — int32 SpinCount = 0;
275 Цикл — for (uint32 CurrentState = State.load(std::memory_order_relaxed);;)
278   Если (LIKELY(!(CurrentState & (LockCountMask | MayHaveWaitingLockFlag))))
280     Вызывает checkSlow((CurrentState & SharedLockCountMask) != SharedLockCountMask)
281     Если (LIKELY(State.compare_exchange_weak(CurrentState, CurrentState + (1 << SharedLockCountShift), std::memory_order_acquire, std::memory_order_relaxed)))
283       Вызывает Link.Push(this)
284       Завершает вызов без значения
286     Переходит к следующей итерации — continue;
290   Если (LIKELY(!(CurrentState & MayHaveWaitingLockFlag) && SpinCount < SpinLimit))
292     Вызывает FPlatformProcess::Yield()
293     Операция — ++SpinCount
294     Записывает в CurrentState значение State.load(std::memory_order_relaxed)
295     Переходит к следующей итерации — continue;
299   Если (LIKELY(!(CurrentState & MayHaveWaitingSharedLockFlag)))
301     Если (UNLIKELY(!State.compare_exchange_weak(CurrentState, CurrentState | MayHaveWaitingSharedLockFlag, std::memory_order_relaxed)))
303       Переходит к следующей итерации — continue;
305     Обновляет CurrentState операцией |= с MayHaveWaitingSharedLockFlag
310   Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope _(false);
313   Вызывает ParkingLot::Wait(GetSharedLockAddress(), [this, CurrentState] { return State.load(std::memory_order_relaxed) == CurrentState; }, nullptr)
317   Записывает в CurrentState значение State.load(std::memory_order_relaxed)
```

<a id="sym-1188547"></a>

## UE::FSharedRecursiveMutex::LockSharedSlow::__anon11d05a1a0202

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 314 · function

```
UE::FSharedRecursiveMutex::LockSharedSlow::__anon11d05a1a0202
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [this, CurrentState]
315 Возвращает State.load(std::memory_order_relaxed) == CurrentState
```

<a id="sym-1188548"></a>

## UE::FSharedRecursiveMutex::UnlockShared

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 321 · function

```
void UE::FSharedRecursiveMutex::UnlockShared(Core::Private::FSharedRecursiveMutexLink & Link)
```

AST · строки 321–344

```
323 Вызывает Link.Pop()
326 Объявляет — const uint32 LastState = State.fetch_sub(1 << SharedLockCountShift, std::memory_order_release);
327 Вызывает checkSlow(LastState & SharedLockCountMask)
328 Объявляет — constexpr uint32 WakeState = MayHaveWaitingLockFlag | (1 << SharedLockCountShift);
329 Если (UNLIKELY((LastState & ~MayHaveWaitingSharedLockFlag) == WakeState))
333   Вызывает ParkingLot::WakeOne(GetLockAddress(), [this](ParkingLot::FWakeState WakeState) -> uint64 { if (!WakeState.bDidWake) { // Keep the flag until no thread wakes, otherwise shared locks may win before // an exclusive lock has a chance. State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed); } return 0; })
```

<a id="sym-1188549"></a>

## UE::FSharedRecursiveMutex::UnlockShared::__anon11d05a1a0302

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 334 · function

```
uint64 UE::FSharedRecursiveMutex::UnlockShared::__anon11d05a1a0302(ParkingLot::FWakeState WakeState)
```

Лямбда AST · строки 334–342

```
333 Захват лямбды — [this]
335 Если (!WakeState.bDidWake)
339   Вызывает State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed)
341 Возвращает 0
```

<a id="sym-1188550"></a>

## UE::FSharedRecursiveMutex::WakeWaitingThreads

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 346 · function

```
FORCENOINLINE void UE::FSharedRecursiveMutex::WakeWaitingThreads(uint32 LastState)
```

AST · строки 346–385

```
348 Если (LastState & MayHaveWaitingLockFlag)
351   Объявляет — bool bDidWake = false;
352   Вызывает ParkingLot::WakeOne(GetLockAddress(), [this, &bDidWake](ParkingLot::FWakeState WakeState) -> uint64 { if (!WakeState.bDidWake) { // Keep the flag until no thread wakes, otherwise shared locks may win before // an exclusive lock has a chance. State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed); } bDidWake = WakeState.bDidWake; return 0; })
363   Если (bDidWake)
365     Завершает вызов без значения
370   Если (!(LastState & MayHaveWaitingSharedLockFlag))
372     Записывает в LastState значение State.load(std::memory_order_relaxed)
376 Если (LastState & MayHaveWaitingSharedLockFlag)
380   Если (State.fetch_and(~MayHaveWaitingSharedLockFlag, std::memory_order_relaxed) & MayHaveWaitingSharedLockFlag)
382     Вызывает ParkingLot::WakeAll(GetSharedLockAddress())
```

<a id="sym-1188551"></a>

## UE::FSharedRecursiveMutex::WakeWaitingThreads::__anon11d05a1a0402

Source/Runtime/Core/Private/Async/SharedRecursiveMutex.cpp, строка 353 · function

```
uint64 UE::FSharedRecursiveMutex::WakeWaitingThreads::__anon11d05a1a0402(ParkingLot::FWakeState WakeState)
```

Лямбда AST · строки 353–362

```
352 Захват лямбды — [this, &bDidWake]
354 Если (!WakeState.bDidWake)
358   Вызывает State.fetch_and(~MayHaveWaitingLockFlag, std::memory_order_relaxed)
360 Записывает в bDidWake значение WakeState.bDidWake
361 Возвращает 0
```

<a id="sym-1188552"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTaskGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1188553"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 43 · prototype

```
DEFINE_STAT(STAT_FReturnGraphTask)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1188554"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_FTriggerEventGraphTask)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1188555"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_ParallelFor)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1188556"></a>

## DEFINE_STAT

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_ParallelForTask)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1188557"></a>

## ENamedThreads::FRenderThreadStatics::RenderThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 64 · prototype

```
TAtomic<Type> ENamedThreads::FRenderThreadStatics::RenderThread(ENamedThreads::GameThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188558"></a>

## ENamedThreads::FRenderThreadStatics::RenderThread_Local

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 65 · prototype

```
TAtomic<Type> ENamedThreads::FRenderThreadStatics::RenderThread_Local(ENamedThreads::GameThread_Local)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188559"></a>

## ThreadSwitchForABTest

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 155 · function

```
void ThreadSwitchForABTest(const TArray<FString> & Args)
```

AST · строки 155–171

```
157 Если (Args.Num() == 2)
159   Ветка препроцессора — #if CREATE_HIPRI_TASK_THREADS
160     Записывает в ENamedThreads::bHasHighPriorityThreads значение !!FCString::Atoi(*Args[0])
162   Ветка препроцессора — #if CREATE_BACKGROUND_TASK_THREADS
163     Записывает в ENamedThreads::bHasBackgroundThreads значение !!FCString::Atoi(*Args[1])
166 Иначе
168   Вызывает UE_LOGF(LogConsoleResponse, Display, "This command requires two arguments, both 0 or 1 to control the use of high priority and background priority threads, respectively.")
170 Вызывает UE_LOGF(LogConsoleResponse, Display, "High priority task threads: %d    Background priority threads: %d", ENamedThreads::bHasHighPriorityThreads, ENamedThreads::bHasBackgroundThreads)
```

<a id="sym-1188560"></a>

## FProfileRec::FProfileRec

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 209 · function

```
FProfileRec::FProfileRec()
```

Выполняет присваивание Name из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в Name значение nullptr
```

<a id="sym-1188561"></a>

## DumpProfile

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 215 · prototype

```
void DumpProfile()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188564)

<a id="sym-1188562"></a>

## FProfileRecScope::FProfileRecScope

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 221 · function

```
FProfileRecScope::FProfileRecScope(FProfileRec * InTarget,const TCHAR * InName)
```

AST · строки 221–230

```
222 Инициализирует — : Target(InTarget) , SampleIndex(InTarget->NumSamplesStarted.Increment() - 1) , StartCycles(FPlatformTime::Cycles())
226 Если (SampleIndex == 0 && !Target->Name)
228   Записывает в Target->Name значение InName
```

<a id="sym-1188563"></a>

## FProfileRecScope::~FProfileRecScope

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 231 · function

```
FProfileRecScope::~FProfileRecScope()
```

AST · строки 231–251

```
233 Если (SampleIndex < 1000)
235   Записывает в Target->Samples[SampleIndex] значение FPlatformTime::Cycles() - StartCycles
236   Если (Target->NumSamplesFinished.Increment() == 1000)
238     Вызывает Target->NumSamplesFinished.Reset()
239     Вызывает FPlatformMisc::MemoryBarrier()
240     Объявляет — uint64 Total = 0;
241     Цикл — for (int32 Index = 0; Index < 1000; Index++)
243       Обновляет Total операцией += с Target->Samples[Index]
245     Объявляет — float MsPer = FPlatformTime::GetSecondsPerCycle() * double(Total);
246     Вызывает UE_LOGF(LogTemp, Display, "%6.4f ms / scope %ls",MsPer, Target->Name)
248     Вызывает Target->NumSamplesStarted.Reset()
```

<a id="sym-1188564"></a>

## DumpProfile

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 254 · function

```
void DumpProfile()
```

AST · строки 254–257

```
255 Пустое тело функции.
```

<a id="sym-1188565"></a>

## GetTraceIds

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 267 · function

```
TArray<TaskTrace::FId> GetTraceIds(const FGraphEventArray & Tasks)
```

AST · строки 267–285

```
269 Ветка препроцессора — #if UE_TASK_TRACE_ENABLED
270   Объявляет — TArray<TaskTrace::FId> TasksIds;
271   Вызывает TasksIds.Reserve(Tasks.Num())
273   Перебор — for (const FGraphEventRef& Task : Tasks)
275     Если (Task.IsValid())
277       Вызывает TasksIds.Add(Task->GetTraceId())
281   Возвращает TasksIds
282   Ветка препроцессора — #else
283     Возвращает {}
```

<a id="sym-1188566"></a>

## FChaosMode::FState::FState

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 312 · function

```
FChaosMode::FState::FState()
```

AST · строки 312–346

```
313 Инициализирует — : Enabled(0)
315 Объявляет — FRandomStream Stream((int32)FPlatformTime::Cycles());
316 Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
318   Записывает в DelayTimes[Index] значение Stream.GetFraction()
321 Цикл — for (int32 Cube = 0; Cube < 2; Cube++)
323   Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
325     Обновляет DelayTimes[Index] операцией *= с Stream.GetFraction()
329 Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
331   Обновляет DelayTimes[Index] операцией *= с 0.00001f
334 Цикл — for (int32 Zeros = 0; Zeros < NumSamples / 20; Zeros++)
336   Объявляет — int32 Index = Stream.RandHelper(NumSamples);
337   Записывает в DelayTimes[Index] значение 0.0f
340 Цикл — for (int32 Zeros = 0; Zeros < NumSamples / 100; Zeros++)
342   Объявляет — int32 Index = Stream.RandHelper(NumSamples);
343   Записывает в DelayTimes[Index] значение .00005f
```

<a id="sym-1188567"></a>

## FChaosMode::~FChaosMode

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 350 · function

```
FChaosMode::~FChaosMode()
```

AST · строки 350–356

```
352 Если (FState* LocalState = State.load(std::memory_order_relaxed))
354   Операция — delete LocalState
```

<a id="sym-1188568"></a>

## FChaosMode::Delay

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 358 · function

```
void FChaosMode::Delay()
```

AST · строки 358–371

```
360 Объявляет — FState* LocalState = State.load(std::memory_order_acquire);
361 Если (LocalState && LocalState->Enabled)
363   Объявляет — uint32 MyIndex = (uint32)LocalState->Current.Increment();
364   Обновляет MyIndex операцией %= с NumSamples
365   Объявляет — float DelayS = LocalState->DelayTimes[MyIndex];
366   Если (DelayS > 0.0f)
368     Вызывает FPlatformProcess::Sleep(DelayS)
```

<a id="sym-1188569"></a>

## EnableRandomizedThreads

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 374 · function

```
void EnableRandomizedThreads(const TArray<FString> & Args)
```

AST · строки 374–391

```
376 Объявляет — FChaosMode::FState* LocalState = GChaosMode.State.load(std::memory_order_acquire);
377 Если (!LocalState)
379   Записывает в LocalState значение new FChaosMode::FState()
380   Вызывает GChaosMode.State.store(LocalState, std::memory_order_release)
382 Записывает в LocalState->Enabled значение !LocalState->Enabled
383 Если (LocalState->Enabled)
385   Вызывает UE_LOGF(LogConsoleResponse, Display, "Random sleeps are enabled.")
387 Иначе
389   Вызывает UE_LOGF(LogConsoleResponse, Display, "Random sleeps are disabled.")
```

<a id="sym-1188570"></a>

## TestRandomizedThreads

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 399 · function

```
void TestRandomizedThreads()
```

Передаёт управление GChaosMode.Delay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает GChaosMode.Delay()
```

<a id="sym-1188571"></a>

## TestRandomizedThreads

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 406 · function

```
void TestRandomizedThreads()
```

AST · строки 406–408

```
407 Пустое тело функции.
```

<a id="sym-1188572"></a>

## CharFromTaskPriority

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 412 · function

```
TCHAR CharFromTaskPriority(ENamedThreads::Type InPriority)
```

AST · строки 412–419

```
414 Если (InPriority == ENamedThreads::HighThreadPriority)
416   Возвращает TEXT('h')
418 Возвращает TEXT('n')
```

<a id="sym-1188573"></a>

## TaskPriorityFromChar

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 421 · function

```
ENamedThreads::Type TaskPriorityFromChar(TCHAR InChar)
```

AST · строки 421–428

```
423 Если (InChar == TEXT('h'))
425   Возвращает ENamedThreads::HighTaskPriority
427 Возвращает ENamedThreads::NormalTaskPriority
```

<a id="sym-1188574"></a>

## CharFromThreadPriority

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 430 · function

```
TCHAR CharFromThreadPriority(ENamedThreads::Type InPriority)
```

AST · строки 430–441

```
432 Если (InPriority == ENamedThreads::NormalThreadPriority)
434   Возвращает TEXT('n')
436 Если (InPriority == ENamedThreads::HighThreadPriority)
438   Возвращает TEXT('h')
440 Возвращает TEXT('b')
```

<a id="sym-1188575"></a>

## ThreadPriorityFromChar

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 443 · function

```
ENamedThreads::Type ThreadPriorityFromChar(TCHAR InChar)
```

AST · строки 443–454

```
445 Если (InChar == TEXT('n'))
447   Возвращает ENamedThreads::NormalThreadPriority
449 Если (InChar == TEXT('h'))
451   Возвращает ENamedThreads::HighThreadPriority
453 Возвращает ENamedThreads::BackgroundThreadPriority
```

<a id="sym-1188576"></a>

## FAutoConsoleTaskPriority::FAutoConsoleTaskPriority

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 456 · function

```
FAutoConsoleTaskPriority::FAutoConsoleTaskPriority(const TCHAR * Name,const TCHAR * Help,ENamedThreads::Type DefaultThreadPriority,ENamedThreads::Type DefaultTaskPriority,ENamedThreads::Type DefaultTaskPriorityIfForcedToNormalThreadPriority)
```

AST · строки 456–466

```
457 Инициализирует — : RawSetting(ConfigStringFromPriorities(DefaultThreadPriority, DefaultTaskPriority, DefaultTaskPriorityIfForcedToNormalThreadPriority)) , FullHelpText(CreateFullHelpText(Name, Help)) , Variable(Name, RawSetting, *FullHelpText, FConsoleVariableDelegate::CreateRaw(this, &FAutoConsoleTaskPriority::OnSettingChanged), ECVF_Default) , ThreadPriority(DefaultThreadPriority) , TaskPriority(DefaultTaskPriority) , TaskPriorityIfForcedToNormalThreadPriority(DefaultTaskPriorityIfForcedToNormalThreadPriority)
465 Вызывает check(TaskPriorityIfForcedToNormalThreadPriority != ENamedThreads::UnusedAnchor || ThreadPriority == ENamedThreads::NormalThreadPriority)
```

<a id="sym-1188577"></a>

## FAutoConsoleTaskPriority::CreateFullHelpText

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 468 · function

```
FString FAutoConsoleTaskPriority::CreateFullHelpText(const TCHAR * Name,const TCHAR * OriginalHelp)
```

AST · строки 468–476

```
470 Возвращает FString::Printf( TEXT("%s\n" "Arguments are three characters: [ThreadPriority][TaskPriority][TaskPriorityIfForcedToNormalThreadPriority] " "where ThreadPriority is 'h' or 'n' or 'b' (high/normal/background) and TaskPriority is 'h' or 'n' (high/normal). " "Example: %s bnh") , OriginalHelp, Name)
```

<a id="sym-1188578"></a>

## FAutoConsoleTaskPriority::ConfigStringFromPriorities

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 478 · function

```
FString FAutoConsoleTaskPriority::ConfigStringFromPriorities(ENamedThreads::Type InThreadPriority,ENamedThreads::Type InTaskPriority,ENamedThreads::Type InTaskPriorityBackup)
```

AST · строки 478–487

```
480 Объявляет — const TCHAR OutName[4] = { CharFromThreadPriority(InThreadPriority), CharFromTaskPriority(InTaskPriority), CharFromTaskPriority(InTaskPriorityBackup), TEXT('\0') };
486 Возвращает FString(OutName)
```

<a id="sym-1188579"></a>

## FAutoConsoleTaskPriority::OnSettingChanged

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 489 · function

```
void FAutoConsoleTaskPriority::OnSettingChanged(IConsoleVariable * InVariable)
```

AST · строки 489–503

```
491 Если (RawSetting.Len() > 0)
493   Записывает в ThreadPriority значение ThreadPriorityFromChar(RawSetting[0])
495 Если (RawSetting.Len() > 1)
497   Записывает в TaskPriority значение TaskPriorityFromChar(RawSetting[1])
499 Если (RawSetting.Len() > 2)
501   Записывает в TaskPriorityIfForcedToNormalThreadPriority значение TaskPriorityFromChar(RawSetting[2])
```

<a id="sym-1188580"></a>

## FTaskThreadBase::FTaskThreadBase

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 516 · function

```
FTaskThreadBase::FTaskThreadBase()
```

AST · строки 516–522

```
517 Инициализирует — : ThreadId(ENamedThreads::AnyThread) , PerThreadIDTLSSlot(FPlatformTLS::InvalidTlsSlot) , OwnerWorker(nullptr)
521 Вызывает NewTasks.Reset(128)
```

<a id="sym-1188581"></a>

## FTaskThreadBase::Setup

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 529 · function

```
void FTaskThreadBase::Setup(ENamedThreads::Type InThreadId,uint32 InPerThreadIDTLSSlot,FWorkerThread * InOwnerWorker)
```

AST · строки 529–535

```
531 Записывает в ThreadId значение InThreadId
532 Вызывает check(ThreadId >= 0)
533 Записывает в PerThreadIDTLSSlot значение InPerThreadIDTLSSlot
534 Записывает в OwnerWorker значение InOwnerWorker
```

<a id="sym-1188582"></a>

## FTaskThreadBase::InitializeForCurrentThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 540 · function

```
void FTaskThreadBase::InitializeForCurrentThread()
```

Передаёт управление FPlatformTLS::SetTlsValue с аргументами PerThreadIDTLSSlot,OwnerWorker. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает FPlatformTLS::SetTlsValue(PerThreadIDTLSSlot,OwnerWorker)
```

<a id="sym-1188583"></a>

## FTaskThreadBase::GetThreadId

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 546 · function

```
ENamedThreads::Type FTaskThreadBase::GetThreadId() const
```

AST · строки 546–550

```
548 Вызывает checkThreadGraph(OwnerWorker)
549 Возвращает ThreadId
```

<a id="sym-1188584"></a>

## FTaskThreadBase::ProcessTasksUntilQuit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 553 · prototype

```
void FTaskThreadBase::ProcessTasksUntilQuit(int32 QueueIndex)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188585"></a>

## FTaskThreadBase::ProcessTasksUntilIdle

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 556 · function

```
uint64 FTaskThreadBase::ProcessTasksUntilIdle(int32 QueueIndex)
```

AST · строки 556–560

```
558 Вызывает check(0)
559 Возвращает 0
```

<a id="sym-1188586"></a>

## FTaskThreadBase::EnqueueFromThisThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 568 · function

```
void FTaskThreadBase::EnqueueFromThisThread(int32 QueueIndex,FBaseGraphTask * Task)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает check(0)
```

<a id="sym-1188587"></a>

## FTaskThreadBase::RequestQuit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 581 · prototype

```
void FTaskThreadBase::RequestQuit(int32 QueueIndex)
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188588"></a>

## FTaskThreadBase::EnqueueFromOtherThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 588 · function

```
bool FTaskThreadBase::EnqueueFromOtherThread(int32 QueueIndex,FBaseGraphTask * Task)
```

AST · строки 588–592

```
590 Вызывает check(0)
591 Возвращает false
```

<a id="sym-1188589"></a>

## FTaskThreadBase::WakeUp

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 594 · prototype

```
void FTaskThreadBase::WakeUp(int32 QueueIndex=0)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188590"></a>

## FTaskThreadBase::IsProcessingTasks

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 600 · prototype

```
bool FTaskThreadBase::IsProcessingTasks(int32 QueueIndex)
```

Явное объявление · строки 600–600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188591"></a>

## FTaskThreadBase::Tick

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 605 · function

```
void FTaskThreadBase::Tick()
```

Передаёт управление ProcessTasksUntilIdle с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает ProcessTasksUntilIdle(0)
```

<a id="sym-1188592"></a>

## FTaskThreadBase::Init

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 620 · function

```
bool FTaskThreadBase::Init()
```

AST · строки 620–624

```
622 Вызывает InitializeForCurrentThread()
623 Возвращает true
```

<a id="sym-1188593"></a>

## FTaskThreadBase::Run

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 632 · function

```
uint32 FTaskThreadBase::Run()
```

AST · строки 632–638

```
634 Вызывает check(OwnerWorker)
635 Вызывает ProcessTasksUntilQuit(0)
636 Вызывает FMemory::ClearAndDisableTLSCachesOnCurrentThread()
637 Возвращает 0
```

<a id="sym-1188594"></a>

## FTaskThreadBase::Stop

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 643 · function

```
void FTaskThreadBase::Stop()
```

Передаёт управление RequestQuit с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 643–646

```
645 Вызывает RequestQuit(-1)
```

<a id="sym-1188595"></a>

## FTaskThreadBase::Exit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 651 · function

```
void FTaskThreadBase::Exit()
```

AST · строки 651–653

```
652 Пустое тело функции.
```

<a id="sym-1188596"></a>

## FTaskThreadBase::GetSingleThreadInterface

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 658 · function

```
FSingleThreadRunnable * FTaskThreadBase::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 658–661

```
660 Возвращает this
```

<a id="sym-1188597"></a>

## FNamedTaskThread::ProcessTasksUntilQuit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 685 · function

```
void FNamedTaskThread::ProcessTasksUntilQuit(int32 QueueIndex)
```

AST · строки 685–698

```
687 Вызывает check(Queue(QueueIndex).StallRestartEvent)
689 Записывает в Queue(QueueIndex).QuitForReturn значение false
690 Вызывает verify(++Queue(QueueIndex).RecursionGuard == 1)
691 Объявляет — const bool bIsMultiThread = FTaskGraphInterface::IsMultithread();
692 Тело цикла — do
694   Объявляет — const bool bAllowStall = bIsMultiThread;
695   Вызывает ProcessTasksNamedThread(QueueIndex, bAllowStall)
692 Условие продолжения — (!Queue(QueueIndex).QuitForReturn && !Queue(QueueIndex).QuitForShutdown && bIsMultiThread)
697 Вызывает verify(!--Queue(QueueIndex).RecursionGuard)
```

<a id="sym-1188598"></a>

## FNamedTaskThread::ProcessTasksUntilIdle

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 700 · function

```
uint64 FNamedTaskThread::ProcessTasksUntilIdle(int32 QueueIndex)
```

AST · строки 700–709

```
702 Вызывает check(Queue(QueueIndex).StallRestartEvent)
704 Записывает в Queue(QueueIndex).QuitForReturn значение false
705 Вызывает verify(++Queue(QueueIndex).RecursionGuard == 1)
706 Объявляет — uint64 ProcessedTasks = ProcessTasksNamedThread(QueueIndex, false);
707 Вызывает verify(!--Queue(QueueIndex).RecursionGuard)
708 Возвращает ProcessedTasks
```

<a id="sym-1188599"></a>

## FNamedTaskThread::ProcessTasksNamedThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 712 · function

```
uint64 FNamedTaskThread::ProcessTasksNamedThread(int32 QueueIndex,bool bAllowStall)
```

AST · строки 712–820

```
714 Объявляет — uint64 ProcessedTasks = 0;
715 Ветка препроцессора — #if UE_EXTERNAL_PROFILING_ENABLED
716   Объявляет — static thread_local bool bOnce = false;
717   Если (!bOnce)
719     Объявляет — FExternalProfiler* Profiler = FActiveExternalProfilerBase::GetActiveProfiler();
720     Если (Profiler)
722       Вызывает Profiler->SetThreadName(ThreadIdToName(ThreadId))
724     Записывает в bOnce значение true
728 Объявляет — TStatId StallStatId;
729 Объявляет — bool bCountAsStall = false;
730 Ветка препроцессора — #if STATS
731   Объявляет — TStatId StatName;
732   Объявляет — FCycleCounter ProcessingTasks;
733   Если (ThreadId == ENamedThreads::GameThread)
735     Записывает в StatName значение GET_STATID(STAT_TaskGraph_GameTasks)
736     Записывает в StallStatId значение GET_STATID(STAT_TaskGraph_GameStalls)
737     Записывает в bCountAsStall значение true
739   Иначе
739     Если (ThreadId == ENamedThreads::GetRenderThread())
741       Если (QueueIndex > 0)
743         Записывает в StallStatId значение GET_STATID(STAT_TaskGraph_RenderStalls)
744         Записывает в bCountAsStall значение true
748     Иначе
750       Записывает в StatName значение GET_STATID(STAT_TaskGraph_OtherTasks)
751       Записывает в StallStatId значение GET_STATID(STAT_TaskGraph_OtherStalls)
754       Записывает в bCountAsStall значение ThreadId != ENamedThreads::RHIThread
756   Объявляет — bool bTasksOpen = false;
757   Если (FThreadStats::IsCollectingData(StatName))
759     Записывает в bTasksOpen значение true
760     Вызывает ProcessingTasks.Start(StatName)
763 Объявляет — const bool bIsRenderThreadMainQueue = (ENamedThreads::GetThreadIndex(ThreadId) == ENamedThreads::ActualRenderingThread) && (QueueIndex == 0);
764 Цикл с условием — while (!Queue(QueueIndex).QuitForReturn)
766   Объявляет — const bool bIsRenderThreadAndPolling = bIsRenderThreadMainQueue && (GRenderThreadPollPeriodMs >= 0);
767   Объявляет — const bool bStallQueueAllowStall = bAllowStall && !bIsRenderThreadAndPolling;
768   Объявляет — FBaseGraphTask* Task = Queue(QueueIndex).StallQueue.Pop(0, bStallQueueAllowStall);
769   Вызывает TestRandomizedThreads()
770   Если (!Task)
772     Ветка препроцессора — #if STATS
773       Если (bTasksOpen)
775         Вызывает ProcessingTasks.Stop()
776         Записывает в bTasksOpen значение false
779     Если (bAllowStall)
781       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitForTasks)
783       Объявляет — FScopeCycleCounter Scope(StallStatId, EStatFlags::Verbose);
784       Вызывает Queue(QueueIndex).StallRestartEvent->Wait(bIsRenderThreadAndPolling ? GRenderThreadPollPeriodMs : MAX_uint32, bCountAsStall)
785       Если (Queue(QueueIndex).QuitForShutdown)
787         Возвращает ProcessedTasks
789       Вызывает TestRandomizedThreads()
791       Ветка препроцессора — #if STATS
792         Если (!bTasksOpen && FThreadStats::IsCollectingData(StatName))
794           Записывает в bTasksOpen значение true
795           Вызывает ProcessingTasks.Start(StatName)
798       Переходит к следующей итерации — continue;
800     Иначе
802       Выходит из ближайшего цикла или switch — break;
805   Иначе
807     Вызывает Task->Execute(NewTasks, ENamedThreads::Type(ThreadId | (QueueIndex << ENamedThreads::QueueIndexShift)), true)
808     Операция — ProcessedTasks++
809     Вызывает TestRandomizedThreads()
812 Ветка препроцессора — #if STATS
813   Если (bTasksOpen)
815     Вызывает ProcessingTasks.Stop()
816     Записывает в bTasksOpen значение false
819 Возвращает ProcessedTasks
```

<a id="sym-1188600"></a>

## FNamedTaskThread::EnqueueFromThisThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 821 · function

```
void FNamedTaskThread::EnqueueFromThisThread(int32 QueueIndex,FBaseGraphTask * Task)
```

AST · строки 821–827

```
823 Вызывает checkThreadGraph(Task && Queue(QueueIndex).StallRestartEvent)
824 Объявляет — uint32 PriIndex = ENamedThreads::GetTaskPriority(Task->GetThreadToExecuteOn()) ? 0 : 1;
825 Объявляет — int32 ThreadToStart = Queue(QueueIndex).StallQueue.Push(Task, PriIndex);
826 Вызывает check(ThreadToStart < 0)
```

<a id="sym-1188601"></a>

## FNamedTaskThread::RequestQuit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 829 · function

```
void FNamedTaskThread::RequestQuit(int32 QueueIndex)
```

AST · строки 829–851

```
832 Если (!Queue(0).StallRestartEvent)
834   Завершает вызов без значения
836 Если (QueueIndex == -1)
839   Вызывает checkThreadGraph(Queue(0).StallRestartEvent)
840   Вызывает checkThreadGraph(Queue(1).StallRestartEvent)
841   Записывает в Queue(0).QuitForShutdown значение true
842   Записывает в Queue(1).QuitForShutdown значение true
843   Вызывает Queue(0).StallRestartEvent->Trigger()
844   Вызывает Queue(1).StallRestartEvent->Trigger()
846 Иначе
848   Вызывает checkThreadGraph(Queue(QueueIndex).StallRestartEvent)
849   Записывает в Queue(QueueIndex).QuitForReturn значение true
```

<a id="sym-1188602"></a>

## FNamedTaskThread::EnqueueFromOtherThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 853 · function

```
bool FNamedTaskThread::EnqueueFromOtherThread(int32 QueueIndex,FBaseGraphTask * Task)
```

AST · строки 853–870

```
855 Вызывает TestRandomizedThreads()
856 Вызывает checkThreadGraph(Task && Queue(QueueIndex).StallRestartEvent)
858 Объявляет — uint32 PriIndex = ENamedThreads::GetTaskPriority(Task->GetThreadToExecuteOn()) ? 0 : 1;
859 Объявляет — int32 ThreadToStart = Queue(QueueIndex).StallQueue.Push(Task, PriIndex);
861 Если (ThreadToStart >= 0)
863   Вызывает checkThreadGraph(ThreadToStart == 0)
864   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_TaskGraph_EnqueueFromOtherThread_Trigger)
865   Вызывает TASKGRAPH_SCOPE_CYCLE_COUNTER(1, STAT_TaskGraph_EnqueueFromOtherThread_Trigger)
866   Вызывает Queue(QueueIndex).StallRestartEvent->Trigger()
867   Возвращает true
869 Возвращает false
```

<a id="sym-1188603"></a>

## FNamedTaskThread::IsProcessingTasks

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 872 · function

```
bool FNamedTaskThread::IsProcessingTasks(int32 QueueIndex)
```

AST · строки 872–875

```
874 Возвращает !!Queue(QueueIndex).RecursionGuard
```

<a id="sym-1188604"></a>

## FNamedTaskThread::WakeUp

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 877 · function

```
void FNamedTaskThread::WakeUp(int32 QueueIndex)
```

AST · строки 877–882

```
879 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_TaskGraph_Wakeup_Trigger)
880 Вызывает TASKGRAPH_SCOPE_CYCLE_COUNTER(1, STAT_TaskGraph_Wakeup_Trigger)
881 Вызывает Queue(QueueIndex).StallRestartEvent->Trigger()
```

<a id="sym-1188605"></a>

## FNamedTaskThread::ThreadIdToName

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 887 · function

```
const TCHAR * FNamedTaskThread::ThreadIdToName(ENamedThreads::Type ThreadId)
```

AST · строки 887–905

```
889 Если (ThreadId == ENamedThreads::GameThread)
891   Возвращает TEXT("Game Thread")
893 Иначе
893   Если (ThreadId == ENamedThreads::GetRenderThread())
895     Возвращает TEXT("Render Thread")
897   Иначе
897     Если (ThreadId == ENamedThreads::RHIThread)
899       Возвращает TEXT("RHI Thread")
901     Иначе
903       Возвращает TEXT("Unknown Named Thread")
```

<a id="sym-1188606"></a>

## FNamedTaskThread::FThreadTaskQueue::FThreadTaskQueue

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 925 · function

```
FNamedTaskThread::FThreadTaskQueue::FThreadTaskQueue()
```

AST · строки 925–932

```
926 Инициализирует — : RecursionGuard(0) , QuitForReturn(false) , QuitForShutdown(false) , StallRestartEvent(FPlatformProcess::GetSynchEventFromPool(false))
930 Пустое тело функции.
```

<a id="sym-1188607"></a>

## FNamedTaskThread::FThreadTaskQueue::~FThreadTaskQueue

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 933 · function

```
FNamedTaskThread::FThreadTaskQueue::~FThreadTaskQueue()
```

AST · строки 933–937

```
935 Вызывает FPlatformProcess::ReturnSynchEventToPool(StallRestartEvent)
936 Записывает в StallRestartEvent значение nullptr
```

<a id="sym-1188608"></a>

## FNamedTaskThread::Queue

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 940 · function

```
FThreadTaskQueue & FNamedTaskThread::Queue(int32 QueueIndex)
```

Границы Ctags · строки 940–944

```
942 Вызывает checkThreadGraph(QueueIndex >= 0 && QueueIndex < ENamedThreads::NumQueues)
943 Возвращает Queues[QueueIndex]
```

<a id="sym-1188609"></a>

## FNamedTaskThread::Queue

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 945 · function

```
const FThreadTaskQueue & FNamedTaskThread::Queue(int32 QueueIndex) const
```

Границы Ctags · строки 945–949

```
947 Вызывает checkThreadGraph(QueueIndex >= 0 && QueueIndex < ENamedThreads::NumQueues)
948 Возвращает Queues[QueueIndex]
```

<a id="sym-1188610"></a>

## FTaskThreadAnyThread::FTaskThreadAnyThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 961 · function

```
FTaskThreadAnyThread::FTaskThreadAnyThread(int32 InPriorityIndex)
```

AST · строки 961–964

```
962 Инициализирует — : PriorityIndex(InPriorityIndex)
963 Пустое тело функции.
```

<a id="sym-1188611"></a>

## FTaskThreadAnyThread::ProcessTasksUntilQuit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 965 · function

```
void FTaskThreadAnyThread::ProcessTasksUntilQuit(int32 QueueIndex)
```

AST · строки 965–977

```
967 Если (PriorityIndex != (ENamedThreads::BackgroundThreadPriority >> ENamedThreads::ThreadPriorityShift))
969   Вызывает FMemory::SetupTLSCachesOnCurrentThread()
971 Вызывает check(!QueueIndex)
972 Объявляет — const bool bIsMultiThread = FTaskGraphInterface::IsMultithread();
973 Тело цикла — do
975   Вызывает ProcessTasks()
973 Условие продолжения — (!Queue.QuitForShutdown && bIsMultiThread)
```

<a id="sym-1188612"></a>

## FTaskThreadAnyThread::ProcessTasksUntilIdle

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 979 · function

```
uint64 FTaskThreadAnyThread::ProcessTasksUntilIdle(int32 QueueIndex)
```

AST · строки 979–990

```
981 Если (FTaskGraphInterface::IsMultithread() == false)
983   Возвращает ProcessTasks()
985 Иначе
987   Вызывает check(0)
988   Возвращает 0
```

<a id="sym-1188613"></a>

## FTaskThreadAnyThread::RequestQuit

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1000 · function

```
void FTaskThreadAnyThread::RequestQuit(int32 QueueIndex)
```

AST · строки 1000–1008

```
1002 Вызывает check(QueueIndex < 1)
1005 Вызывает checkThreadGraph(Queue.StallRestartEvent)
1006 Записывает в Queue.QuitForShutdown значение true
1007 Вызывает Queue.StallRestartEvent->Trigger()
```

<a id="sym-1188614"></a>

## FTaskThreadAnyThread::WakeUp

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1010 · function

```
void FTaskThreadAnyThread::WakeUp(int32 QueueIndex=0)
```

AST · строки 1010–1015

```
1012 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_TaskGraph_Wakeup_Trigger)
1013 Вызывает TASKGRAPH_SCOPE_CYCLE_COUNTER(1, STAT_TaskGraph_Wakeup_Trigger)
1014 Вызывает Queue.StallRestartEvent->Trigger()
```

<a id="sym-1188615"></a>

## FTaskThreadAnyThread::StallForTuning

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1017 · function

```
void FTaskThreadAnyThread::StallForTuning(bool Stall)
```

AST · строки 1017–1029

```
1019 Если (Stall)
1021   Вызывает Queue.StallForTuning.Lock()
1022   Записывает в Queue.bStallForTuning значение true
1024 Иначе
1026   Записывает в Queue.bStallForTuning значение false
1027   Вызывает Queue.StallForTuning.Unlock()
```

<a id="sym-1188616"></a>

## FTaskThreadAnyThread::IsProcessingTasks

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1034 · function

```
bool FTaskThreadAnyThread::IsProcessingTasks(int32 QueueIndex)
```

AST · строки 1034–1038

```
1036 Вызывает check(!QueueIndex)
1037 Возвращает !!Queue.RecursionGuard
```

<a id="sym-1188617"></a>

## FTaskThreadAnyThread::Run

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1041 · function

```
uint32 FTaskThreadAnyThread::Run()
```

AST · строки 1041–1054

```
1043 Объявляет — static thread_local bool bOnce = false;
1044 Если (!bOnce)
1046   Объявляет — FExternalProfiler* Profiler = FActiveExternalProfilerBase::GetActiveProfiler();
1047   Если (Profiler)
1049     Вызывает Profiler->SetThreadName(ThreadPriorityToName(PriorityIndex))
1051   Записывает в bOnce значение true
1053 Возвращает FTaskThreadBase::Run()
```

<a id="sym-1188618"></a>

## FTaskThreadAnyThread::ThreadPriorityToName

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1060 · function

```
const TCHAR * FTaskThreadAnyThread::ThreadPriorityToName(int32 PriorityIdx)
```

AST · строки 1060–1079

```
1062 Обновляет PriorityIdx операцией <<= с ENamedThreads::ThreadPriorityShift
1063 Если (PriorityIdx == ENamedThreads::HighThreadPriority)
1065   Возвращает TEXT("Task Thread HP")
1067 Иначе
1067   Если (PriorityIdx == ENamedThreads::NormalThreadPriority)
1069     Возвращает TEXT("Task Thread NP")
1071   Иначе
1071     Если (PriorityIdx == ENamedThreads::BackgroundThreadPriority)
1073       Возвращает TEXT("Task Thread BP")
1075     Иначе
1077       Возвращает TEXT("Task Thread Unknown Priority")
```

<a id="sym-1188619"></a>

## FTaskThreadAnyThread::ProcessTasks

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1087 · function

```
uint64 FTaskThreadAnyThread::ProcessTasks()
```

AST · строки 1087–1177

```
1089 Объявляет — TStatId StallStatId;
1090 Объявляет — bool bCountAsStall = true;
1091 Объявляет — uint64 ProcessedTasks = 0;
1092 Ветка препроцессора — #if STATS
1093   Объявляет — TStatId StatName;
1094   Объявляет — FCycleCounter ProcessingTasks;
1095   Записывает в StatName значение GET_STATID(STAT_TaskGraph_OtherTasks)
1096   Записывает в StallStatId значение GET_STATID(STAT_TaskGraph_OtherStalls)
1097   Объявляет — bool bTasksOpen = false;
1098   Если (FThreadStats::IsCollectingData(StatName))
1100     Записывает в bTasksOpen значение true
1101     Вызывает ProcessingTasks.Start(StatName)
1104 Вызывает verify(++Queue.RecursionGuard == 1)
1105 Объявляет — bool bDidStall = false;
1106 Цикл с условием — while (1)
1108   Объявляет — FBaseGraphTask* Task = FindWork();
1109   Если (!Task)
1111     Ветка препроцессора — #if STATS
1112       Если (bTasksOpen)
1114         Вызывает ProcessingTasks.Stop()
1115         Записывает в bTasksOpen значение false
1119     Вызывает TestRandomizedThreads()
1120     Объявляет — const bool bIsMultithread = FTaskGraphInterface::IsMultithread();
1121     Если (bIsMultithread)
1123       Объявляет — FScopeCycleCounter Scope(StallStatId, EStatFlags::Verbose);
1124       Вызывает Queue.StallRestartEvent->Wait(MAX_uint32, bCountAsStall)
1125       Записывает в bDidStall значение true
1127     Если (Queue.QuitForShutdown || !bIsMultithread)
1129       Выходит из ближайшего цикла или switch — break;
1131     Вызывает TestRandomizedThreads()
1133     Ветка препроцессора — #if STATS
1134       Если (FThreadStats::IsCollectingData(StatName))
1136         Записывает в bTasksOpen значение true
1137         Вызывает ProcessingTasks.Start(StatName)
1140     Переходит к следующей итерации — continue;
1142   Вызывает TestRandomizedThreads()
1143   Ветка препроцессора — #if YIELD_BETWEEN_TASKS
1145     Если (!bDidStall && PriorityIndex == (ENamedThreads::BackgroundThreadPriority >> ENamedThreads::ThreadPriorityShift))
1147       Вызывает FPlatformProcess::Sleep(0)
1150   Записывает в bDidStall значение false
1151   Вызывает Task->Execute(NewTasks, ENamedThreads::Type(ThreadId), true)
1152   Операция — ProcessedTasks++
1153   Вызывает TestRandomizedThreads()
1154   Если (Queue.bStallForTuning)
1156     Ветка препроцессора — #if STATS
1157       Если (bTasksOpen)
1159         Вызывает ProcessingTasks.Stop()
1160         Записывает в bTasksOpen значение false
1164     Объявляет — FScopeLock Lock(&Queue.StallForTuning);
1166     Ветка препроцессора — #if STATS
1167       Если (FThreadStats::IsCollectingData(StatName))
1169         Записывает в bTasksOpen значение true
1170         Вызывает ProcessingTasks.Start(StatName)
1175 Вызывает verify(!--Queue.RecursionGuard)
1176 Возвращает ProcessedTasks
```

<a id="sym-1188620"></a>

## FTaskThreadAnyThread::FThreadTaskQueue::FThreadTaskQueue

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1192 · function

```
FTaskThreadAnyThread::FThreadTaskQueue::FThreadTaskQueue()
```

AST · строки 1192–1199

```
1193 Инициализирует — : StallRestartEvent(FPlatformProcess::GetSynchEventFromPool(false)) , RecursionGuard(0) , QuitForShutdown(false) , bStallForTuning(false)
1197 Пустое тело функции.
```

<a id="sym-1188621"></a>

## FTaskThreadAnyThread::FThreadTaskQueue::~FThreadTaskQueue

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1200 · function

```
FTaskThreadAnyThread::FThreadTaskQueue::~FThreadTaskQueue()
```

AST · строки 1200–1204

```
1202 Вызывает FPlatformProcess::ReturnSynchEventToPool(StallRestartEvent)
1203 Записывает в StallRestartEvent значение nullptr
```

<a id="sym-1188622"></a>

## FTaskThreadAnyThread::FindWork

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1211 · prototype

```
FBaseGraphTask * FTaskThreadAnyThread::FindWork()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188652)

Комментарий исходника

```
Internal function to call the system looking for work. Called from this thread.
@return New task to process.
```

<a id="sym-1188623"></a>

## FWorkerThread::FWorkerThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1234 · function

```
FWorkerThread::FWorkerThread()
```

AST · строки 1234–1239

```
1235 Инициализирует — : TaskGraphWorker(nullptr) , RunnableThread(nullptr) , bAttached(false)
1238 Пустое тело функции.
```

<a id="sym-1188624"></a>

## FTaskGraphCompatibilityImplementation::FTaskGraphCompatibilityImplementation

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1272 · function

```
FTaskGraphCompatibilityImplementation::FTaskGraphCompatibilityImplementation(int32 InNumWorkerThreads)
```

AST · строки 1272–1311

```
1273 Инициализирует — : NumWorkerThreads(FForkProcessHelper::IsForkedMultithreadInstance() ? CVar_ForkedProcess_MaxWorkerThreads : InNumWorkerThreads)
1275 Вызывает TaskTrace::Init()
1277 Если (FTaskGraphInterface::IsMultithread())
1279   Если (NumWorkerThreads <= 3)
1281     Записывает в GNumForegroundWorkers значение 1
1284   Записывает в NumBackgroundWorkers значение FMath::Max(1, NumWorkerThreads - FMath::Min<int>(GNumForegroundWorkers, NumWorkerThreads))
1285   Записывает в NumForegroundWorkers значение FMath::Max(1, NumWorkerThreads - NumBackgroundWorkers)
1287   Вызывает LowLevelTasks::FScheduler::Get().StartWorkers(NumForegroundWorkers, NumBackgroundWorkers, FForkProcessHelper::IsForkedMultithreadInstance() ? FThread::Forkable : FThread::NonForkable, FPlatformAffinity::GetTaskThreadPriority(), FPlatformAffinity::GetTaskBPThreadPriority())
1289   Записывает в NumNamedThreads значение ENamedThreads::ActualRenderingThread + 1
1290   Записывает в ENamedThreads::bHasBackgroundThreads значение 1
1291   Записывает в ENamedThreads::bHasHighPriorityThreads значение 1
1293 Иначе
1295   Вызывает LowLevelTasks::FScheduler::Get().StopWorkers()
1296   Записывает в NumNamedThreads значение ENamedThreads::ActualRenderingThread
1297   Записывает в ENamedThreads::bHasBackgroundThreads значение 0
1298   Записывает в ENamedThreads::bHasHighPriorityThreads значение 0
1300 Вызывает NamedThreads.AddDefaulted(NumNamedThreads)
1302 Вызывает check(!ReentrancyCheck.GetValue())
1303 Вызывает ReentrancyCheck.Increment()
1304 Записывает в PerThreadIDTLSSlot значение FPlatformTLS::AllocTlsSlot()
1306 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < NumNamedThreads; ThreadIndex++)
1308   Записывает в NamedThreads[ThreadIndex].TaskGraphWorker значение new FNamedTaskThread
1309   Вызывает NamedThreads[ThreadIndex].TaskGraphWorker->Setup(ENamedThreads::Type(ThreadIndex), PerThreadIDTLSSlot, &NamedThreads[ThreadIndex])
```

<a id="sym-1188625"></a>

## FTaskGraphCompatibilityImplementation::~FTaskGraphCompatibilityImplementation

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1313 · function

```
FTaskGraphCompatibilityImplementation::~FTaskGraphCompatibilityImplementation()
```

AST · строки 1313–1329

```
1315 Вызывает FCoreDelegates::TSConfigReadyForUse().RemoveAll(this)
1317 Перебор — for (auto& Callback : ShutdownCallbacks)
1319   Вызывает Callback()
1321 Вызывает ShutdownCallbacks.Empty()
1322 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < NumNamedThreads; ThreadIndex++)
1324   Вызывает Thread(ThreadIndex).RequestQuit(-1)
1325   Записывает в NamedThreads[ThreadIndex].bAttached значение false
1327 Вызывает LowLevelTasks::FScheduler::Get().StopWorkers()
1328 Вызывает FPlatformTLS::FreeTlsSlot(PerThreadIDTLSSlot)
```

<a id="sym-1188626"></a>

## FTaskGraphCompatibilityImplementation::Get

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1335 · function

```
FTaskGraphCompatibilityImplementation & FTaskGraphCompatibilityImplementation::Get()
```

Границы Ctags · строки 1335–1339

```
1337 Вызывает checkThreadGraph(TaskGraphImplementationSingleton)
1338 Возвращает *static_cast<FTaskGraphCompatibilityImplementation*>(TaskGraphImplementationSingleton)
```

<a id="sym-1188627"></a>

## FTaskGraphCompatibilityImplementation::operator new

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1341 · function

```
void * FTaskGraphCompatibilityImplementation::operator new(size_t Size)
```

Возвращает результат FMemory::Malloc с аргументами Size, 128u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1344

```
1343 Возвращает FMemory::Malloc(Size, 128u)
```

<a id="sym-1188628"></a>

## FTaskGraphCompatibilityImplementation::operator delete

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1346 · function

```
void FTaskGraphCompatibilityImplementation::operator delete(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 1346–1349

```
1348 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1188629"></a>

## FTaskGraphCompatibilityImplementation::SetTaskThreadPriorities

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1351 · function

```
void FTaskGraphCompatibilityImplementation::SetTaskThreadPriorities(EThreadPriority Pri)
```

AST · строки 1351–1361

```
1353 Если (FTaskGraphInterface::IsMultithread())
1355   Записывает в NumBackgroundWorkers значение FMath::Max(1, NumWorkerThreads - FMath::Min<int>(GNumForegroundWorkers, NumWorkerThreads))
1356   Записывает в NumForegroundWorkers значение FMath::Max(1, NumWorkerThreads - NumBackgroundWorkers)
1358   Вызывает LowLevelTasks::FScheduler::Get().StopWorkers()
1359   Вызывает LowLevelTasks::FScheduler::Get().StartWorkers(NumForegroundWorkers, NumBackgroundWorkers, FForkProcessHelper::IsForkedMultithreadInstance() ? FThread::Forkable : FThread::NonForkable, Pri, FPlatformAffinity::GetTaskBPThreadPriority())
```

<a id="sym-1188630"></a>

## FTaskGraphCompatibilityImplementation::QueueTask

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1364 · function

```
void FTaskGraphCompatibilityImplementation::QueueTask(class FBaseGraphTask * Task,bool bWakeUpWorker,ENamedThreads::Type InThreadToExecuteOn,ENamedThreads::Type InCurrentThreadIfKnown)
```

AST · строки 1364–1391

```
1366 Вызывает check(ENamedThreads::GetThreadIndex(InThreadToExecuteOn) != ENamedThreads::AnyThread)
1368 Объявляет — ENamedThreads::Type CurrentThreadIfKnown;
1369 Если (ENamedThreads::GetThreadIndex(InCurrentThreadIfKnown) == ENamedThreads::AnyThread)
1371   Записывает в CurrentThreadIfKnown значение GetCurrentThread()
1373 Иначе
1375   Записывает в CurrentThreadIfKnown значение ENamedThreads::GetThreadIndex(InCurrentThreadIfKnown)
1376   Вызывает checkThreadGraph(CurrentThreadIfKnown == ENamedThreads::GetThreadIndex(GetCurrentThread()))
1379 Объявляет — int32 QueueToExecuteOn = ENamedThreads::GetQueueIndex(InThreadToExecuteOn);
1380 Записывает в InThreadToExecuteOn значение ENamedThreads::GetThreadIndex(InThreadToExecuteOn)
1381 Объявляет — FTaskThreadBase* Target = &Thread(InThreadToExecuteOn);
1382 Если (InThreadToExecuteOn == ENamedThreads::GetThreadIndex(CurrentThreadIfKnown))
1384   Вызывает Target->EnqueueFromThisThread(QueueToExecuteOn, Task)
1386 Иначе
1388   Вызывает Target->EnqueueFromOtherThread(QueueToExecuteOn, Task)
```

<a id="sym-1188631"></a>

## FTaskGraphCompatibilityImplementation::GetNumWorkerThreads

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1393 · function

```
int32 FTaskGraphCompatibilityImplementation::GetNumWorkerThreads()
```

AST · строки 1393–1396

```
1395 Возвращает LowLevelTasks::FScheduler::Get().GetNumWorkers()
```

<a id="sym-1188632"></a>

## FTaskGraphCompatibilityImplementation::GetNumForegroundThreads

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1398 · function

```
int32 FTaskGraphCompatibilityImplementation::GetNumForegroundThreads()
```

AST · строки 1398–1401

```
1400 Возвращает NumForegroundWorkers
```

<a id="sym-1188633"></a>

## FTaskGraphCompatibilityImplementation::GetNumBackgroundThreads

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1403 · function

```
int32 FTaskGraphCompatibilityImplementation::GetNumBackgroundThreads()
```

AST · строки 1403–1406

```
1405 Возвращает NumBackgroundWorkers
```

<a id="sym-1188634"></a>

## FTaskGraphCompatibilityImplementation::IsCurrentThreadKnown

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1408 · function

```
bool FTaskGraphCompatibilityImplementation::IsCurrentThreadKnown()
```

AST · строки 1408–1411

```
1410 Возвращает FPlatformTLS::GetTlsValue(PerThreadIDTLSSlot) != nullptr || LowLevelTasks::FTask::GetActiveTask() != nullptr
```

<a id="sym-1188635"></a>

## FTaskGraphCompatibilityImplementation::GetCurrentThreadIfKnown

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1413 · function

```
ENamedThreads::Type FTaskGraphCompatibilityImplementation::GetCurrentThreadIfKnown(bool bLocalQueue)
```

AST · строки 1413–1421

```
1415 Объявляет — ENamedThreads::Type Result = GetCurrentThread();
1416 Если (bLocalQueue && ENamedThreads::GetThreadIndex(Result) >= 0 && ENamedThreads::GetThreadIndex(Result) < NumNamedThreads)
1418   Записывает в Result значение ENamedThreads::Type(int32(Result) | int32(ENamedThreads::LocalQueue))
1420 Возвращает Result
```

<a id="sym-1188636"></a>

## FTaskGraphCompatibilityImplementation::IsThreadProcessingTasks

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1423 · function

```
bool FTaskGraphCompatibilityImplementation::IsThreadProcessingTasks(ENamedThreads::Type ThreadToCheck)
```

AST · строки 1423–1429

```
1425 Объявляет — int32 QueueIndex = ENamedThreads::GetQueueIndex(ThreadToCheck);
1426 Записывает в ThreadToCheck значение ENamedThreads::GetThreadIndex(ThreadToCheck)
1427 Вызывает check(ThreadToCheck >= 0 && ThreadToCheck < NumNamedThreads)
1428 Возвращает Thread(ThreadToCheck).IsProcessingTasks(QueueIndex)
```

<a id="sym-1188637"></a>

## FTaskGraphCompatibilityImplementation::AttachToThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1433 · function

```
void FTaskGraphCompatibilityImplementation::AttachToThread(ENamedThreads::Type CurrentThread)
```

AST · строки 1433–1439

```
1435 Записывает в CurrentThread значение ENamedThreads::GetThreadIndex(CurrentThread)
1436 Вызывает check(CurrentThread >= 0 && CurrentThread < NumNamedThreads)
1437 Вызывает check(!NamedThreads[CurrentThread].bAttached)
1438 Вызывает Thread(CurrentThread).InitializeForCurrentThread()
```

<a id="sym-1188638"></a>

## FTaskGraphCompatibilityImplementation::ProcessThreadUntilIdle

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1441 · function

```
uint64 FTaskGraphCompatibilityImplementation::ProcessThreadUntilIdle(ENamedThreads::Type CurrentThread)
```

AST · строки 1441–1448

```
1443 Объявляет — int32 QueueIndex = ENamedThreads::GetQueueIndex(CurrentThread);
1444 Записывает в CurrentThread значение ENamedThreads::GetThreadIndex(CurrentThread)
1445 Вызывает check(CurrentThread >= 0 && CurrentThread < NumNamedThreads)
1446 Вызывает check(CurrentThread == GetCurrentThread())
1447 Возвращает Thread(CurrentThread).ProcessTasksUntilIdle(QueueIndex)
```

<a id="sym-1188639"></a>

## FTaskGraphCompatibilityImplementation::ProcessThreadUntilRequestReturn

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1450 · function

```
void FTaskGraphCompatibilityImplementation::ProcessThreadUntilRequestReturn(ENamedThreads::Type CurrentThread)
```

AST · строки 1450–1457

```
1452 Объявляет — int32 QueueIndex = ENamedThreads::GetQueueIndex(CurrentThread);
1453 Записывает в CurrentThread значение ENamedThreads::GetThreadIndex(CurrentThread)
1454 Вызывает check(CurrentThread >= 0 && CurrentThread < NumNamedThreads)
1455 Вызывает check(CurrentThread == GetCurrentThread())
1456 Вызывает Thread(CurrentThread).ProcessTasksUntilQuit(QueueIndex)
```

<a id="sym-1188640"></a>

## FTaskGraphCompatibilityImplementation::RequestReturn

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1459 · function

```
void FTaskGraphCompatibilityImplementation::RequestReturn(ENamedThreads::Type CurrentThread)
```

AST · строки 1459–1465

```
1461 Объявляет — int32 QueueIndex = ENamedThreads::GetQueueIndex(CurrentThread);
1462 Записывает в CurrentThread значение ENamedThreads::GetThreadIndex(CurrentThread)
1463 Вызывает check(CurrentThread != ENamedThreads::AnyThread)
1464 Вызывает Thread(CurrentThread).RequestQuit(QueueIndex)
```

<a id="sym-1188641"></a>

## FTaskGraphCompatibilityImplementation::WaitUntilTasksComplete

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1467 · function

```
void FTaskGraphCompatibilityImplementation::WaitUntilTasksComplete(const FGraphEventArray & Tasks,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread)
```

AST · строки 1467–1506

```
1469 Объявляет — TaskTrace::FWaitingScope WaitingScope(GetTraceIds(Tasks));
1470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WaitUntilTasksComplete)
1473 Объявляет — const UE::FTimeout NeverTimeout = UE::FTimeout::Never();
1474 Объявляет — bool bAllTasksCompleted = true;
1475 Перебор — for (const FGraphEventRef& Task : Tasks)
1477   Если (Task.IsValid())
1479     Вызывает Task->TryRetractAndExecute(NeverTimeout)
1481     Обновляет bAllTasksCompleted операцией &= с Task->IsCompleted()
1485 Если (bAllTasksCompleted)
1487   Завершает вызов без значения
1490 Объявляет — ENamedThreads::Type NamedThreadWithFlags = CurrentThreadIfKnown;
1491 Если (ENamedThreads::GetThreadIndex(CurrentThreadIfKnown) == ENamedThreads::AnyThread)
1493   Объявляет — bool bIsHiPri = !!ENamedThreads::GetTaskPriority(CurrentThreadIfKnown);
1494   Объявляет — int32 Priority = ENamedThreads::GetThreadPriorityIndex(CurrentThreadIfKnown);
1495   Вызывает check(!ENamedThreads::GetQueueIndex(CurrentThreadIfKnown))
1496   Записывает в CurrentThreadIfKnown значение ENamedThreads::GetThreadIndex(GetCurrentThread())
1497   Записывает в NamedThreadWithFlags значение ENamedThreads::SetPriorities(CurrentThreadIfKnown, Priority, bIsHiPri)
1499 Иначе
1501   Записывает в CurrentThreadIfKnown значение ENamedThreads::GetThreadIndex(CurrentThreadIfKnown)
1502   Вызывает check(CurrentThreadIfKnown == ENamedThreads::GetThreadIndex(GetCurrentThread()))
1505 Вызывает WaitOnNamedThreadForTasks(Tasks, CurrentThreadIfKnown, NamedThreadWithFlags)
```

<a id="sym-1188642"></a>

## FTaskGraphCompatibilityImplementation::WaitOnNamedThreadForTasks

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1508 · function

```
void FTaskGraphCompatibilityImplementation::WaitOnNamedThreadForTasks(const FGraphEventArray & Tasks,ENamedThreads::Type BaseNamedThread,ENamedThreads::Type NamedThreadWithFlags)
```

AST · строки 1508–1539

```
1510 Если (BaseNamedThread != ENamedThreads::AnyThread && BaseNamedThread < NumNamedThreads && !IsThreadProcessingTasks(NamedThreadWithFlags))
1512   Вызывает TGraphTask<FReturnGraphTask>::CreateTask(&Tasks, NamedThreadWithFlags).ConstructAndDispatchWhenReady(NamedThreadWithFlags)
1513   Вызывает ProcessThreadUntilRequestReturn(NamedThreadWithFlags)
1514   Завершает вызов без значения
1517 Если (!FTaskGraphInterface::IsMultithread())
1519   Объявляет — bool bAnyPending = false;
1520   Цикл — for (int32 Index = 0; Index < Tasks.Num(); Index++)
1522     Объявляет — FGraphEvent* Task = Tasks[Index].GetReference();
1523     Если (Task && !Task->IsComplete())
1525       Записывает в bAnyPending значение true
1526       Выходит из ближайшего цикла или switch — break;
1529   Если (!bAnyPending)
1531     Завершает вызов без значения
1533   Вызывает UE_LOGF(LogTaskGraph, Fatal, "Recursive waits are not allowed in single threaded mode.")
1537 Объявляет — FScopedEvent Event;
1538 Вызывает TriggerEventWhenTasksComplete(Event.Get(), Tasks, BaseNamedThread)
```

<a id="sym-1188643"></a>

## FTaskGraphCompatibilityImplementation::ProcessUntilTasksComplete

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1541 · function

```
bool FTaskGraphCompatibilityImplementation::ProcessUntilTasksComplete(const FGraphEventArray & Tasks,ENamedThreads::Type CurrentThreadIfKnown,const FProcessTasksUpdateCallback & IdleWorkUpdate)
```

AST · строки 1541–1655

```
1543 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessUntilTasksComplete)
1545 Объявляет — ENamedThreads::Type NamedThreadWithFlags = CurrentThreadIfKnown;
1546 Если (ENamedThreads::GetThreadIndex(CurrentThreadIfKnown) == ENamedThreads::AnyThread)
1548   Объявляет — bool bIsHiPri = !!ENamedThreads::GetTaskPriority(CurrentThreadIfKnown);
1549   Объявляет — int32 Priority = ENamedThreads::GetThreadPriorityIndex(CurrentThreadIfKnown);
1550   Вызывает check(!ENamedThreads::GetQueueIndex(CurrentThreadIfKnown))
1551   Записывает в CurrentThreadIfKnown значение ENamedThreads::GetThreadIndex(GetCurrentThread())
1552   Записывает в NamedThreadWithFlags значение ENamedThreads::SetPriorities(CurrentThreadIfKnown, Priority, bIsHiPri)
1554 Иначе
1556   Записывает в CurrentThreadIfKnown значение ENamedThreads::GetThreadIndex(CurrentThreadIfKnown)
1557   Вызывает check(CurrentThreadIfKnown == ENamedThreads::GetThreadIndex(GetCurrentThread()))
1561 Объявляет — TArray<FGraphEvent*> RemainingTasks;
1562 Вызывает RemainingTasks.SetNumUninitialized(Tasks.Num())
1563 Цикл — for (int32 TaskIndex = 0; TaskIndex < Tasks.Num(); TaskIndex++)
1565   Записывает в RemainingTasks[TaskIndex] значение Tasks[TaskIndex].GetReference()
1566   Если (!ensure(RemainingTasks[TaskIndex] != nullptr))
1569     Вызывает UE_LOGF(LogTaskGraph, Error, "ProcessUntilTasksComplete was passed an invalid event!")
1570     Возвращает false
1575 Объявляет — EProcessTasksOperation CurrentOperation = EProcessTasksOperation::ProcessNamedThreadTasks;
1577 Объявляет — const UE::FTimeout NeverTimeout = UE::FTimeout::Never();
1578 Объявляет — bool bHasOtherTasks = true;
1580 Цикл с условием — while (CurrentOperation != EProcessTasksOperation::StopProcessing)
1582   Если (CurrentOperation == EProcessTasksOperation::ProcessNamedThreadTasks)
1585     Вызывает ProcessThreadUntilIdle(NamedThreadWithFlags)
1587   Иначе
1587     Если (CurrentOperation == EProcessTasksOperation::ProcessAllOtherTasks || CurrentOperation == EProcessTasksOperation::ProcessOneOtherTask)
1589       Записывает в bHasOtherTasks значение false
1590       Цикл — for (int32 TaskIndex = 0; TaskIndex < RemainingTasks.Num(); TaskIndex++)
1592         Объявляет — FGraphEvent* Task = RemainingTasks[TaskIndex];
1594         Если (!Task->IsNamedThreadTask())
1596           Записывает в bHasOtherTasks значение true
1597           Если (Task->TryRetractAndExecute(NeverTimeout) && CurrentOperation == EProcessTasksOperation::ProcessOneOtherTask)
1599             Выходит из ближайшего цикла или switch — break;
1604     Иначе
1604       Если (CurrentOperation == EProcessTasksOperation::WaitUntilComplete)
1606         Объявляет — FGraphEventArray TasksToWaitOn;
1607         Перебор — for (FGraphEvent* TaskEvent : RemainingTasks)
1609           Вызывает TasksToWaitOn.Add(TaskEvent->GetCompletionEvent())
1612         Объявляет — TaskTrace::FWaitingScope WaitingScope(GetTraceIds(TasksToWaitOn));
1613         Вызывает WaitOnNamedThreadForTasks(TasksToWaitOn, CurrentThreadIfKnown, NamedThreadWithFlags)
1616         Возвращает true
1620   Цикл — for (int32 TaskIndex = RemainingTasks.Num() - 1; TaskIndex >= 0; TaskIndex--)
1622     Если (RemainingTasks[TaskIndex]->IsCompleted())
1624       Вызывает RemainingTasks.RemoveAtSwap(TaskIndex, EAllowShrinking::No)
1628   Если (RemainingTasks.Num() == 0)
1631     Возвращает true
1635   Если (IdleWorkUpdate)
1637     Записывает в CurrentOperation значение IdleWorkUpdate(RemainingTasks.Num())
1638     Вызывает check(CurrentOperation >= EProcessTasksOperation::ProcessAllOtherTasks && CurrentOperation <= EProcessTasksOperation::StopProcessing)
1640   Иначе
1642     Записывает в CurrentOperation значение EProcessTasksOperation::ProcessAllOtherTasks
1645   Если ((CurrentOperation == EProcessTasksOperation::ProcessAllOtherTasks || CurrentOperation == EProcessTasksOperation::ProcessOneOtherTask) && !bHasOtherTasks)
1649     Записывает в CurrentOperation значение EProcessTasksOperation::WaitUntilComplete
1654 Возвращает false
```

<a id="sym-1188644"></a>

## FTaskGraphCompatibilityImplementation::TriggerEventWhenTasksComplete

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1657 · function

```
void FTaskGraphCompatibilityImplementation::TriggerEventWhenTasksComplete(FEvent * InEvent,const FGraphEventArray & Tasks,ENamedThreads::Type CurrentThreadIfKnown=ENamedThreads::AnyThread,ENamedThreads::Type TriggerThread=ENamedThreads::AnyHiPriThreadHiPriTask)
```

AST · строки 1657–1695

```
1659 Вызывает check(InEvent)
1660 Объявляет — bool bAnyPending = true;
1661 Если (Tasks.Num() < 8)
1663   Записывает в bAnyPending значение false
1664   Цикл — for (int32 Index = 0; Index < Tasks.Num(); Index++)
1666     Объявляет — FGraphEvent* Task = Tasks[Index].GetReference();
1667     Если (Task && !Task->IsComplete())
1669       Записывает в bAnyPending значение true
1670       Выходит из ближайшего цикла или switch — break;
1674 Если (!bAnyPending)
1676   Вызывает TestRandomizedThreads()
1677   Вызывает InEvent->Trigger()
1678   Завершает вызов без значения
1685 Вызывает UE::Tasks::Launch( TEXT("TriggerEventWhenTaskComplete"), [InEvent]() { InEvent->Trigger(); }, Tasks, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline )
```

<a id="sym-1188645"></a>

## FTaskGraphCompatibilityImplementation::TriggerEventWhenTasksComplete::__anonc5b6205d0202

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1688 · function

```
FTaskGraphCompatibilityImplementation::TriggerEventWhenTasksComplete::__anonc5b6205d0202()
```

Лямбда AST · строки 1688–1690

```
1687 Захват лямбды — [InEvent]
1689 Вызывает InEvent->Trigger()
```

<a id="sym-1188646"></a>

## FTaskGraphCompatibilityImplementation::AddShutdownCallback

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1697 · function

```
void FTaskGraphCompatibilityImplementation::AddShutdownCallback(TFunction<void ()> & Callback)
```

Передаёт управление ShutdownCallbacks.Emplace с аргументами Callback. Сам вызов записан как отдельная инструкция.

AST · строки 1697–1700

```
1699 Вызывает ShutdownCallbacks.Emplace(Callback)
```

<a id="sym-1188647"></a>

## FTaskGraphCompatibilityImplementation::WakeNamedThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1702 · function

```
void FTaskGraphCompatibilityImplementation::WakeNamedThread(ENamedThreads::Type ThreadToWake)
```

AST · строки 1702–1709

```
1704 Объявляет — const ENamedThreads::Type ThreadIndex = ENamedThreads::GetThreadIndex(ThreadToWake);
1705 Если (ThreadIndex < NumNamedThreads)
1707   Вызывает Thread(ThreadIndex).WakeUp(ENamedThreads::GetQueueIndex(ThreadToWake))
```

<a id="sym-1188648"></a>

## FTaskGraphCompatibilityImplementation::FindWork

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1711 · function

```
FBaseGraphTask * FTaskGraphCompatibilityImplementation::FindWork(ENamedThreads::Type ThreadInNeed)
```

AST · строки 1711–1715

```
1713 Вызывает check(false)
1714 Возвращает nullptr
```

<a id="sym-1188649"></a>

## FTaskGraphCompatibilityImplementation::StallForTuning

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1717 · function

```
void FTaskGraphCompatibilityImplementation::StallForTuning(int32 Index,bool Stall)
```

AST · строки 1717–1719

```
1718 Пустое тело функции.
```

<a id="sym-1188650"></a>

## FTaskGraphCompatibilityImplementation::GetCurrentThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1725 · function

```
ENamedThreads::Type FTaskGraphCompatibilityImplementation::GetCurrentThread()
```

AST · строки 1725–1750

```
1727 Объявляет — ENamedThreads::Type CurrentThreadIfKnown = ENamedThreads::AnyThread;
1728 Объявляет — FWorkerThread* TLSPointer = (FWorkerThread*)FPlatformTLS::GetTlsValue(PerThreadIDTLSSlot);
1729 Если (TLSPointer)
1731   Вызывает checkThreadGraph(TLSPointer - NamedThreads.GetData() >= 0 && TLSPointer - NamedThreads.GetData() < NamedThreads.Num())
1732   Объявляет — int32 ThreadIndex = UE_PTRDIFF_TO_INT32(TLSPointer - NamedThreads.GetData());
1733   Вызывает checkThreadGraph(Thread(ThreadIndex).GetThreadId() == ThreadIndex)
1734   Если (ThreadIndex < NumNamedThreads)
1736     Записывает в CurrentThreadIfKnown значение ENamedThreads::Type(ThreadIndex)
1739 Иначе
1741   Объявляет — const LowLevelTasks::FTask* Task = LowLevelTasks::FTask::GetActiveTask();
1742   Если (Task != nullptr)
1744     Объявляет — ENamedThreads::Type ThreadConversion[int(LowLevelTasks::ETaskPriority::Count)] = { ENamedThreads::HighThreadPriority, ENamedThreads::NormalThreadPriority, ENamedThreads::BackgroundThreadPriority, ENamedThreads::BackgroundThreadPriority, ENamedThreads::BackgroundThreadPriority };
1745     Объявляет — ENamedThreads::Type TaskConversion[int(LowLevelTasks::ETaskPriority::Count)] = { ENamedThreads::NormalTaskPriority, ENamedThreads::NormalTaskPriority, ENamedThreads::HighTaskPriority, ENamedThreads::NormalTaskPriority, ENamedThreads::NormalTaskPriority };
1746     Записывает в CurrentThreadIfKnown значение (ENamedThreads::Type)(ENamedThreads::AnyThread | ThreadConversion[int(Task->GetPriority())] | TaskConversion[int(Task->GetPriority())])
1749 Возвращает CurrentThreadIfKnown
```

<a id="sym-1188651"></a>

## FTaskGraphCompatibilityImplementation::Thread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1757 · function

```
FTaskThreadBase & FTaskGraphCompatibilityImplementation::Thread(int32 Index)
```

Границы Ctags · строки 1757–1761

```
1759 Вызывает checkThreadGraph(NamedThreads[Index].TaskGraphWorker->GetThreadId() == Index)
1760 Возвращает *NamedThreads[Index].TaskGraphWorker
```

<a id="sym-1188652"></a>

## FTaskThreadAnyThread::FindWork

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1768 · function

```
FBaseGraphTask * FTaskThreadAnyThread::FindWork()
```

Возвращает результат TaskGraphImplementationSingleton->FindWork с аргументами ThreadId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1768–1771

```
1770 Возвращает TaskGraphImplementationSingleton->FindWork(ThreadId)
```

<a id="sym-1188653"></a>

## FTaskGraphInterface::Startup

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1776 · function

```
void FTaskGraphInterface::Startup(int32 NumThreads)
```

AST · строки 1776–1797

```
1779 Ветка препроцессора — #if defined(UE_TASKGRAPH_THREAD_LIMIT)
1780   Записывает в NumThreads значение FMath::Min(NumThreads, int32(UE_TASKGRAPH_THREAD_LIMIT))
1787 Объявляет — bool bIsCookCommandlet = FParse::Param(FCommandLine::Get(), TEXT("cookcommandlet")) || FParse::Param(FCommandLine::Get(), TEXT("run=cook"));
1788 Если (!bIsCookCommandlet)
1790   Записывает в GNumForegroundWorkers значение FMath::Max(FMath::DivideAndRoundUp(NumThreads, 21), 2)
1793 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-foregroundworkers="), GNumForegroundWorkers)
1794 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-oversubscriptionratio="), GTaskGraphOversubscriptionRatio)
1796 Записывает в TaskGraphImplementationSingleton значение new FTaskGraphCompatibilityImplementation(NumThreads)
```

<a id="sym-1188654"></a>

## FTaskGraphInterface::Shutdown

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1799 · function

```
void FTaskGraphInterface::Shutdown()
```

AST · строки 1799–1803

```
1801 Операция — delete TaskGraphImplementationSingleton
1802 Записывает в TaskGraphImplementationSingleton значение nullptr
```

<a id="sym-1188655"></a>

## FTaskGraphInterface::IsRunning

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1805 · function

```
bool FTaskGraphInterface::IsRunning()
```

Результат определяет оператор != для левого операнда TaskGraphImplementationSingleton и правого операнда NULL.

AST · строки 1805–1808

```
1807 Возвращает TaskGraphImplementationSingleton != NULL
```

<a id="sym-1188656"></a>

## FTaskGraphInterface::Get

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1810 · function

```
FTaskGraphInterface & FTaskGraphInterface::Get()
```

Границы Ctags · строки 1810–1814

```
1812 Вызывает checkThreadGraph(TaskGraphImplementationSingleton)
1813 Возвращает *TaskGraphImplementationSingleton
```

<a id="sym-1188657"></a>

## FTaskGraphInterface::IsMultithread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1816 · function

```
bool FTaskGraphInterface::IsMultithread()
```

AST · строки 1816–1819

```
1818 Возвращает FPlatformProcess::SupportsMultithreading() || (FForkProcessHelper::IsForkedMultithreadInstance() && GAllowTaskGraphForkMultithreading)
```

<a id="sym-1188658"></a>

## GetGraphEventImplAllocator

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1821 · function

```
FGraphEventImplAllocator & GetGraphEventImplAllocator()
```

Границы Ctags · строки 1821–1825

```
1823 Объявляет — static FGraphEventImplAllocator Singleton;
1824 Возвращает Singleton
```

<a id="sym-1188659"></a>

## FBroadcastTask::FBroadcastTask

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1842 · function

```
FBroadcastTask::FBroadcastTask(TFunction<void (ENamedThreads::Type CurrentThread)> & InFunction,double InStartTime,const TCHAR * InName,ENamedThreads::Type InDesiredThread,FThreadSafeCounter * InStallForTaskThread,FEvent * InTaskEvent,FEvent * InCallerEvent)
```

AST · строки 1842–1851

```
1843 Инициализирует — : Function(InFunction) , DesiredThread(InDesiredThread) , StallForTaskThread(InStallForTaskThread) , TaskEvent(InTaskEvent) , CallerEvent(InCallerEvent) , StartTime(InStartTime) , Name(InName)
1850 Пустое тело функции.
```

<a id="sym-1188660"></a>

## FBroadcastTask::GetDesiredThread

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1852 · function

```
ENamedThreads::Type FBroadcastTask::GetDesiredThread()
```

AST · строки 1852–1855

```
1854 Возвращает DesiredThread
```

<a id="sym-1188661"></a>

## FBroadcastTask::GetStatId

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1857 · function

```
TStatId FBroadcastTask::GetStatId() const
```

Возвращает результат GET_STATID с аргументами STAT_FBroadcastTask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1857–1860

```
1859 Возвращает GET_STATID(STAT_FBroadcastTask)
```

<a id="sym-1188662"></a>

## FBroadcastTask::GetSubsequentsMode

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1862 · function

```
ESubsequentsMode::Type FBroadcastTask::GetSubsequentsMode()
```

AST · строки 1862–1862

```
1862 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1188663"></a>

## FBroadcastTask::DoTask

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1863 · function

```
void FBroadcastTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 1863–1902

```
1865 Объявляет — auto LogWarningIfSlow = [this](const TCHAR* Msg) { const bool bNamedThread = TaskEvent == nullptr; // we don't wait for named threads broadcasting, as they can be quite busy, // it may take longer to reach them. do not report slow processing in this case const double ThisTime = FPlatformTime::Seconds() - StartTime; if (!bNamedThread && ThisTime > 0.02) { UE_CLOGF(GPrintBroadcastWarnings, LogTaskGraph, Warning, "Task graph took %6.2fms for %ls to %ls", ThisTime * 1000.0, Name, Msg); } };
1876 Вызывает LogWarningIfSlow(TEXT("receive broadcast."))
1879 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Broadcast_PayloadFunction)
1880 Вызывает Function(CurrentThread)
1883 Вызывает LogWarningIfSlow(TEXT("receive broadcast and do processing."))
1885 Если (StallForTaskThread)
1887   Если (StallForTaskThread->Decrement())
1889     Если (TaskEvent)
1891       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Broadcast_WaitForOthers)
1892       Вызывает TaskEvent->Wait()
1893       Вызывает LogWarningIfSlow(TEXT("receive broadcast do processing and wait for other task threads."))
1896   Иначе
1898     Вызывает CallerEvent->Trigger()
1899     Вызывает LogWarningIfSlow(TEXT("to receive broadcast do processing and trigger other task threads."))
```

<a id="sym-1188664"></a>

## FBroadcastTask::DoTask::__anonc5b6205d0302

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1866 · function

```
FBroadcastTask::DoTask::__anonc5b6205d0302(const TCHAR* Msg)
```

Лямбда AST · строки 1866–1874

```
1865 Захват лямбды — [this]
1867 Объявляет — const bool bNamedThread = TaskEvent == nullptr;
1869 Объявляет — const double ThisTime = FPlatformTime::Seconds() - StartTime;
1870 Если (!bNamedThread && ThisTime > 0.02)
1872   Вызывает UE_CLOGF(GPrintBroadcastWarnings, LogTaskGraph, Warning, "Task graph took %6.2fms for %ls to %ls", ThisTime * 1000.0, Name, Msg)
```

<a id="sym-1188665"></a>

## FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 1913 · function

```
void FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes(bool bDoTaskThreads,bool bDoBackgroundThreads,TFunction<void (ENamedThreads::Type CurrentThread)> & Callback)
```

AST · строки 1913–2009

```
1915 Объявляет — double StartTime = FPlatformTime::Seconds();
1917 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTaskGraphInterface_BroadcastSlow_OnlyUseForSpecialPurposes)
1918 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGraphInterface_BroadcastSlow)
1919 Вызывает check(FPlatformTLS::GetCurrentThreadId() == GGameThreadId)
1921 Вызывает Callback(ENamedThreads::GameThread_Local)
1923 Если (!TaskGraphImplementationSingleton)
1926   Завершает вызов без значения
1930 Объявляет — TArray<FEvent*> TaskEvents;
1932 Объявляет — FEvent* MyEvent = nullptr;
1933 Объявляет — FGraphEventArray TaskThreadTasks;
1934 Объявляет — FThreadSafeCounter StallForTaskThread;
1935 Если (bDoTaskThreads)
1937   Записывает в MyEvent значение FPlatformProcess::GetSynchEventFromPool(false)
1939   Объявляет — int32 Workers = bDoBackgroundThreads ? TaskGraphImplementationSingleton->GetNumWorkerThreads() : GNumForegroundWorkers;
1940   Вызывает StallForTaskThread.Add(Workers)
1942   Вызывает TaskEvents.Reserve(StallForTaskThread.GetValue())
1945   Цикл — for (int32 Index = 0; Index < Workers; Index++)
1947     Объявляет — FEvent* TaskEvent = FPlatformProcess::GetSynchEventFromPool(false);
1948     Вызывает TaskEvents.Add(TaskEvent)
1949     Вызывает TaskThreadTasks.Add(TGraphTask<FBroadcastTask>::CreateTask().ConstructAndDispatchWhenReady(Callback, StartTime, TEXT("NPTask"), ENamedThreads::AnyHiPriThreadHiPriTask, &StallForTaskThread, TaskEvent, MyEvent))
1954   Вызывает check(TaskGraphImplementationSingleton)
1958 Если (bDoTaskThreads)
1960   Вызывает check(MyEvent)
1961   Если (MyEvent && !MyEvent->Wait(3000))
1963     Вызывает UE_LOGF(LogTaskGraph, Log, "FTaskGraphInterface::BroadcastSlow_OnlyUseForSpecialPurposes Broadcast failed after three seconds. Ok during automated tests.")
1965   Перебор — for (FEvent* TaskEvent : TaskEvents)
1967     Вызывает TaskEvent->Trigger()
1970   Объявляет — const double StartTimeInner = FPlatformTime::Seconds();
1971   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Broadcast_WaitForTaskThreads)
1972   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Broadcast_WaitForTaskThreads)
1973   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(TaskThreadTasks, ENamedThreads::GameThread_Local)
1975   Объявляет — const double ThisTime = FPlatformTime::Seconds() - StartTimeInner;
1976   Если (ThisTime > 0.02)
1978     Вызывает UE_CLOGF(GPrintBroadcastWarnings, LogTaskGraph, Warning, "Task graph took %6.2fms to wait for task thread broadcast.", ThisTime * 1000.0)
1984 Если (IsRHIThreadRunning())
1986   Вызывает TGraphTask<FBroadcastTask>::CreateTask().ConstructAndDispatchWhenReady(Callback, StartTime, TEXT("RHIT"), ENamedThreads::SetTaskPriority(ENamedThreads::RHIThread, ENamedThreads::HighTaskPriority), nullptr, nullptr, nullptr)
1988 Объявляет — ENamedThreads::Type RenderThread = ENamedThreads::GetRenderThread();
1989 Если (RenderThread != ENamedThreads::GameThread)
1991   Вызывает TGraphTask<FBroadcastTask>::CreateTask().ConstructAndDispatchWhenReady(Callback, StartTime, TEXT("RT"), ENamedThreads::SetTaskPriority(RenderThread, ENamedThreads::HighTaskPriority), nullptr, nullptr, nullptr)
1994 Перебор — for (FEvent* TaskEvent : TaskEvents)
1996   Вызывает FPlatformProcess::ReturnSynchEventToPool(TaskEvent)
1998 Если (MyEvent)
2000   Вызывает FPlatformProcess::ReturnSynchEventToPool(MyEvent)
2003 Объявляет — const double ThisTime = FPlatformTime::Seconds() - StartTime;
2004 Если (ThisTime > 0.02)
2006   Вызывает UE_CLOGF(GPrintBroadcastWarnings, LogTaskGraph, Warning, "Task graph took %6.2fms to broadcast.", ThisTime * 1000.0)
```

<a id="sym-1188666"></a>

## HandleNumWorkerThreadsToIgnore

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 2011 · function

```
void HandleNumWorkerThreadsToIgnore(const TArray<FString> & Args)
```

AST · строки 2011–2037

```
2013 Если (Args.Num() > 0)
2015   Объявляет — int32 Arg = FCString::Atoi(*Args[0]);
2016   Объявляет — int32 MaxNumPerBank = FTaskGraphInterface::Get().GetNumWorkerThreads() + GNumWorkerThreadsToIgnore;
2017   Если (Arg < MaxNumPerBank && Arg >= 0 && Arg != GNumWorkerThreadsToIgnore)
2019     Если (Arg > GNumWorkerThreadsToIgnore)
2021       Цикл — for (int32 Index = MaxNumPerBank - GNumWorkerThreadsToIgnore - 1; Index >= MaxNumPerBank - Arg; Index--)
2023         Вызывает TaskGraphImplementationSingleton->StallForTuning(Index, true)
2026     Иначе
2028       Цикл — for (int32 Index = MaxNumPerBank - Arg - 1; Index >= MaxNumPerBank - GNumWorkerThreadsToIgnore; Index--)
2030         Вызывает TaskGraphImplementationSingleton->StallForTuning(Index, false)
2033     Записывает в GNumWorkerThreadsToIgnore значение Arg
2036 Вызывает UE_LOGF(LogConsoleResponse, Display, "Currently ignoring %d threads per priority bank", GNumWorkerThreadsToIgnore)
```

<a id="sym-1188667"></a>

## SetTaskThreadPriority

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 2045 · function

```
void SetTaskThreadPriority(const TArray<FString> & Args)
```

AST · строки 2045–2064

```
2047 Объявляет — EThreadPriority Pri = TPri_Normal;
2048 Если (Args.Num() && Args[0] == TEXT("abovenormal"))
2050   Записывает в Pri значение TPri_AboveNormal
2051   Вызывает UE_LOGF(LogConsoleResponse, Display, "Setting task thread priority to above normal.")
2053 Иначе
2053   Если (Args.Num() && Args[0] == TEXT("belownormal"))
2055     Записывает в Pri значение TPri_BelowNormal
2056     Вызывает UE_LOGF(LogConsoleResponse, Display, "Setting task thread priority to below normal.")
2058   Иначе
2060     Вызывает UE_LOGF(LogConsoleResponse, Display, "Setting task thread priority to normal.")
2063 Вызывает FTaskGraphCompatibilityImplementation::Get().SetTaskThreadPriorities(Pri)
```

<a id="sym-1188668"></a>

## WaitForAnyTaskCompleted

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 2076 · function

```
int32 WaitForAnyTaskCompleted(const FGraphEventArray & GraphEvents,FTimespan Timeout)
```

Возвращает результат UE::Tasks::WaitAny с аргументами GraphEvents, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2076–2079

```
2078 Возвращает UE::Tasks::WaitAny(GraphEvents, Timeout)
```

<a id="sym-1188669"></a>

## AnyTaskCompleted

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 2081 · function

```
FGraphEventRef AnyTaskCompleted(const FGraphEventArray & GraphEvents)
```

AST · строки 2081–2129

```
2083 Если (UNLIKELY(GraphEvents.Num() == 0))
2085   Объявляет — FGraphEventRef Result = FGraphEvent::CreateGraphEvent();
2086   Вызывает Result->DispatchSubsequents()
2087   Возвращает Result
2090 Операция — struct FSharedData { explicit FSharedData(uint32 InitRefCount) : RefCount(InitRefCount) { } FGraphEventRef Event = FGraphEvent::CreateGraphEvent(); std::atomic<uint32> RefCount; }
2101 Объявляет — FSharedData* SharedData = new FSharedData(GraphEvents.Num());
2103 Объявляет — FGraphEventRef Result = SharedData->Event;
2105 Перебор — for (const FGraphEventRef& GraphEvent : GraphEvents)
2107   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [SharedData, Num = GraphEvents.Num()] { // cache the local copy as `SharedData` can be concurrently deleted right after decrementing the ref counter FGraphEventRef Event = SharedData->Event; uint32 PrevRefCount = SharedData->RefCount.fetch_sub(1, std::memory_order_acq_rel); // acq_rel to sync between tasks if (UNLIKELY(PrevRefCount == Num)) { // the first completed task Event->DispatchSubsequents(); } else if (UNLIKELY(PrevRefCount == 1)) { // the last competed task delete SharedData; } }, TStatId{}, GraphEvent )
2128 Возвращает Result
```

<a id="sym-1188670"></a>

## AnyTaskCompleted::FSharedData::FSharedData

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 2092 · function

```
AnyTaskCompleted::FSharedData::FSharedData(uint32 InitRefCount)
```

AST · строки 2092–2095

```
2093 Инициализирует — : RefCount(InitRefCount)
2094 Пустое тело функции.
```

<a id="sym-1188671"></a>

## AnyTaskCompleted::__anonc5b6205d0402

Source/Runtime/Core/Private/Async/TaskGraph.cpp, строка 2109 · function

```
AnyTaskCompleted::__anonc5b6205d0402
```

Лямбда AST · строки 2109–2122

```
2108 Захват лямбды — [SharedData, Num = GraphEvents.Num()]
2111 Объявляет — FGraphEventRef Event = SharedData->Event;
2112 Объявляет — uint32 PrevRefCount = SharedData->RefCount.fetch_sub(1, std::memory_order_acq_rel);
2114 Если (UNLIKELY(PrevRefCount == Num))
2116   Вызывает Event->DispatchSubsequents()
2118 Иначе
2118   Если (UNLIKELY(PrevRefCount == 1))
2120     Операция — delete SharedData
```

<a id="sym-1188672"></a>

## TaskTrace::UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 16 · function

```
TaskTrace::UE_TRACE_EVENT_BEGIN(TaskTrace,Init)
```

Границы Ctags · строки 16–82

```
78 Объявляет — static std::atomic<FId> UId{ 0 };
79 Объявляет — FId Id = UId.fetch_add(1, std::memory_order_relaxed);
80 Вызывает checkf(Id != InvalidId, TEXT("TraceId overflow"))
81 Возвращает Id
```

<a id="sym-1188673"></a>

## TaskTrace::Init

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 87 · function

```
void TaskTrace::Init()
```

AST · строки 87–99

```
89 Операция — UE_TRACE_LOG(TaskTrace, Init, TaskChannel) << Init.Version(0)
92 Записывает в bGTaskTraceInitialized значение true
93 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
94   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
96     Записывает в ExecuteTaskSpecId значение FCpuProfilerTrace::OutputEventType("ExecuteTask", __FILE__, __LINE__)
```

<a id="sym-1188674"></a>

## TaskTrace::Created

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 101 · function

```
void TaskTrace::Created(FId TaskId,uint64 TaskSize)
```

AST · строки 101–117

```
103 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
105   Если (!bGTaskTraceInitialized)
107     Завершает вызов без значения
110   Вызывает check(TaskId != InvalidId)
112   Операция — UE_TRACE_LOG(TaskTrace, Created, TaskChannel) << Created.Timestamp(FPlatformTime::Cycles64()) << Created.TaskId(TaskId) << Created.TaskSize(TaskSize)
```

<a id="sym-1188675"></a>

## TaskTrace::Launched

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 119 · function

```
void TaskTrace::Launched(FId TaskId,const TCHAR * DebugName,bool bTracked,ENamedThreads::Type ThreadToExecuteOn,uint64 TaskSize)
```

AST · строки 119–138

```
121 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
123   Если (!bGTaskTraceInitialized)
125     Завершает вызов без значения
128   Вызывает check(TaskId != InvalidId)
130   Операция — UE_TRACE_LOG(TaskTrace, Launched, TaskChannel) << Launched.Timestamp(FPlatformTime::Cycles64()) << Launched.TaskId(TaskId) << Launched.DebugName(DebugName != nullptr ? DebugName : TEXT("")) << Launched.Tracked(bTracked) << Launched.ThreadToExecuteOn(ThreadToExecuteOn) << Launched.TaskSize(TaskSize)
```

<a id="sym-1188676"></a>

## TaskTrace::Scheduled

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 140 · function

```
void TaskTrace::Scheduled(FId TaskId)
```

AST · строки 140–155

```
142 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
144   Если (!bGTaskTraceInitialized)
146     Завершает вызов без значения
149   Вызывает check(TaskId != InvalidId)
151   Операция — UE_TRACE_LOG(TaskTrace, Scheduled, TaskChannel) << Scheduled.Timestamp(FPlatformTime::Cycles64()) << Scheduled.TaskId(TaskId)
```

<a id="sym-1188677"></a>

## TaskTrace::SubsequentAdded

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 157 · function

```
void TaskTrace::SubsequentAdded(FId TaskId,FId SubsequentId)
```

AST · строки 157–178

```
159 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
161   Если (!bGTaskTraceInitialized)
163     Завершает вызов без значения
167   Если (TaskId == InvalidId)
169     Записывает в TaskId значение GenerateTaskId()
172   Вызывает check(SubsequentId != InvalidId)
173   Операция — UE_TRACE_LOG(TaskTrace, SubsequentAdded, TaskChannel) << SubsequentAdded.Timestamp(FPlatformTime::Cycles64()) << SubsequentAdded.TaskId(TaskId) << SubsequentAdded.SubsequentId(SubsequentId)
```

<a id="sym-1188678"></a>

## TaskTrace::Started

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 180 · function

```
void TaskTrace::Started(FId TaskId)
```

AST · строки 180–195

```
182 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
184   Если (!bGTaskTraceInitialized)
186     Завершает вызов без значения
189   Вызывает check(TaskId != InvalidId)
191   Операция — UE_TRACE_LOG(TaskTrace, Started, TaskChannel) << Started.Timestamp(FPlatformTime::Cycles64()) << Started.TaskId(TaskId)
```

<a id="sym-1188679"></a>

## TaskTrace::Finished

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 197 · function

```
void TaskTrace::Finished(FId TaskId)
```

AST · строки 197–212

```
199 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
201   Если (!bGTaskTraceInitialized)
203     Завершает вызов без значения
206   Вызывает check(TaskId != InvalidId)
208   Операция — UE_TRACE_LOG(TaskTrace, Finished, TaskChannel) << Finished.Timestamp(FPlatformTime::Cycles64()) << Finished.TaskId(TaskId)
```

<a id="sym-1188680"></a>

## TaskTrace::Completed

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 214 · function

```
void TaskTrace::Completed(FId TaskId)
```

AST · строки 214–233

```
216 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
218   Если (!bGTaskTraceInitialized)
220     Завершает вызов без значения
224   Если (TaskId == InvalidId)
226     Записывает в TaskId значение GenerateTaskId()
229   Операция — UE_TRACE_LOG(TaskTrace, Completed, TaskChannel) << Completed.Timestamp(FPlatformTime::Cycles64()) << Completed.TaskId(TaskId)
```

<a id="sym-1188681"></a>

## TaskTrace::Destroyed

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 235 · function

```
void TaskTrace::Destroyed(FId TaskId)
```

AST · строки 235–248

```
237 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
239   Если (!bGTaskTraceInitialized)
241     Завершает вызов без значения
244   Операция — UE_TRACE_LOG(TaskTrace, Destroyed, TaskChannel) << Destroyed.Timestamp(FPlatformTime::Cycles64()) << Destroyed.TaskId(TaskId)
```

<a id="sym-1188682"></a>

## TaskTrace::FWaitingScope::FWaitingScope

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 250 · function

```
TaskTrace::FWaitingScope::FWaitingScope(const TArray<FId> & Tasks)
```

AST · строки 250–263

```
252 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
254   Если (!bGTaskTraceInitialized)
256     Завершает вызов без значения
259   Операция — UE_TRACE_LOG(TaskTrace, WaitingStarted, TaskChannel) << WaitingStarted.Timestamp(FPlatformTime::Cycles64()) << WaitingStarted.Tasks(Tasks.GetData(), Tasks.Num())
```

<a id="sym-1188683"></a>

## TaskTrace::FWaitingScope::FWaitingScope

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 265 · function

```
TaskTrace::FWaitingScope::FWaitingScope(FId TaskId)
```

AST · строки 265–278

```
267 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
269   Если (!bGTaskTraceInitialized)
271     Завершает вызов без значения
274   Операция — UE_TRACE_LOG(TaskTrace, WaitingStarted, TaskChannel) << WaitingStarted.Timestamp(FPlatformTime::Cycles64()) << WaitingStarted.Tasks(&TaskId, 1)
```

<a id="sym-1188684"></a>

## TaskTrace::FWaitingScope::~FWaitingScope

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 280 · function

```
TaskTrace::FWaitingScope::~FWaitingScope()
```

AST · строки 280–292

```
282 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel))
284   Если (!bGTaskTraceInitialized)
286     Завершает вызов без значения
289   Операция — UE_TRACE_LOG(TaskTrace, WaitingFinished, TaskChannel) << WaitingFinished.Timestamp(FPlatformTime::Cycles64())
```

<a id="sym-1188685"></a>

## TaskTrace::FTaskTimingEventScope::FTaskTimingEventScope

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 294 · function

```
TaskTrace::FTaskTimingEventScope::FTaskTimingEventScope(TaskTrace::FId InTaskId)
```

AST · строки 294–312

```
296 Записывает в TaskId значение InTaskId
297 Вызывает TaskTrace::Started(TaskId)
301 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
302   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskChannel|CpuChannel) && !IsInRenderingThread())
304     Если (ExecuteTaskSpecId == 0)
306       Записывает в ExecuteTaskSpecId значение FCpuProfilerTrace::OutputEventType("ExecuteTask", __FILE__, __LINE__)
308     Вызывает FCpuProfilerTrace::OutputBeginEvent(ExecuteTaskSpecId)
309     Записывает в bIsActive значение true
```

<a id="sym-1188686"></a>

## TaskTrace::FTaskTimingEventScope::~FTaskTimingEventScope

Source/Runtime/Core/Private/Async/TaskTrace.cpp, строка 314 · function

```
TaskTrace::FTaskTimingEventScope::~FTaskTimingEventScope()
```

AST · строки 314–323

```
316 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
317   Если (bIsActive)
319     Вызывает FCpuProfilerTrace::OutputEndEvent()
322 Вызывает TaskTrace::Finished(TaskId)
```

<a id="sym-1188687"></a>

## SingletonMutexAllocator

Source/Runtime/Core/Private/Async/TransactionallySafeMutexPool.cpp, строка 16 · function

```
FAllocatorType & SingletonMutexAllocator()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static FAllocatorType* Allocator = new (GAllocatorStorage) FAllocatorType;
19 Возвращает *Allocator
```

<a id="sym-1188688"></a>

## UE::Private::TransactionallySafeMutexPool::Allocate

Source/Runtime/Core/Private/Async/TransactionallySafeMutexPool.cpp, строка 22 · function

```
void * UE::Private::TransactionallySafeMutexPool::Allocate()
```

Границы Ctags с фрагментами · строки 22–34

```
24 Объявляет — void* Ptr = nullptr;
25 Операция — UE_AUTORTFM_OPEN { Ptr = SingletonMutexAllocator().Allocate(); }
29 Вложенное определение — UE_AUTORTFM_ONABORT(Ptr)
32 Операция — ;
33 Возвращает AutoRTFM::DidAllocate(Ptr, PooledObjectSize)
```

<a id="sym-1188689"></a>

## UE::Private::TransactionallySafeMutexPool::Free

Source/Runtime/Core/Private/Async/TransactionallySafeMutexPool.cpp, строка 36 · function

```
void UE::Private::TransactionallySafeMutexPool::Free(void * Ptr)
```

Границы Ctags · строки 36–43

```
38 Вложенное определение — UE_AUTORTFM_ONCOMMIT(Ptr)
42 Операция — ;
```

<a id="sym-1188690"></a>

## UE::Private::TransactionallySafeMutexPool::GetNumUsed

Source/Runtime/Core/Private/Async/TransactionallySafeMutexPool.cpp, строка 46 · function

```
int UE::Private::TransactionallySafeMutexPool::GetNumUsed()
```

Границы Ctags · строки 46–49

```
48 Возвращает SingletonMutexAllocator().GetNumUsed().GetValue()
```

<a id="sym-1188691"></a>

## UE::FWordMutex::LockSlow

Source/Runtime/Core/Private/Async/WordMutex.cpp, строка 23 · function

```
void UE::FWordMutex::LockSlow()
```

AST · строки 23–84

```
25 Операция — static_assert((alignof(FWordMutexQueueNode) & QueueMask) == alignof(FWordMutexQueueNode), "Alignment of FWordMutexQueueNode is insufficient to pack flags into the lower bits.");
28 Объявляет — constexpr int32 SpinLimit = 40;
29 Объявляет — int32 SpinCount = 0;
30 Цикл — for (;;)
32   Объявляет — UPTRINT CurrentState = State.load(std::memory_order_relaxed);
36   Если (!(CurrentState & IsLockedFlag))
38     Если (State.compare_exchange_weak(CurrentState, CurrentState | IsLockedFlag, std::memory_order_acquire, std::memory_order_relaxed))
40       Завершает вызов без значения
42     Переходит к следующей итерации — continue;
46   Если (!(CurrentState & QueueMask) && SpinCount < SpinLimit)
48     Вызывает FPlatformProcess::Yield()
49     Операция — ++SpinCount
50     Переходит к следующей итерации — continue;
54   Объявляет — FWordMutexQueueNode Self;
56   Вызывает Self.Event.Reset()
59   Если (FWordMutexQueueNode* Tail = (FWordMutexQueueNode*)(CurrentState & QueueMask))
61     Записывает в Self.Prev значение Tail
63   Иначе
65     Записывает в Self.Next значение &Self
69   Если (!State.compare_exchange_weak(CurrentState, (CurrentState & ~QueueMask) | UPTRINT(&Self), std::memory_order_acq_rel, std::memory_order_relaxed))
71     Переходит к следующей итерации — continue;
76   Объявляет — LowLevelTasks::Private::FOversubscriptionAllowedScope _(false);
79   Вызывает Self.Event.Wait()
82   Записывает в SpinCount значение 0
```

<a id="sym-1188692"></a>

## UE::FWordMutex::UnlockSlow

Source/Runtime/Core/Private/Async/WordMutex.cpp, строка 86 · function

```
void UE::FWordMutex::UnlockSlow(UPTRINT CurrentState)
```

AST · строки 86–164

```
89 Обновляет CurrentState операцией &= с ~IsLockedFlag
91 Цикл — for (;;)
94   Если (State.compare_exchange_weak(CurrentState, CurrentState | IsQueueLockedFlag, std::memory_order_acquire, std::memory_order_relaxed))
96     Обновляет CurrentState операцией |= с IsQueueLockedFlag
97     Выходит из ближайшего цикла или switch — break;
101   Если ((CurrentState & IsQueueLockedFlag) || !(CurrentState & QueueMask))
103     Завершает вызов без значения
107 Цикл — for (;;)
111   Объявляет — FWordMutexQueueNode* Tail = (FWordMutexQueueNode*)(CurrentState & QueueMask);
114   Цикл — for (FWordMutexQueueNode* Node = Tail; !Tail->Next;)
116     Объявляет — FWordMutexQueueNode* Prev = Node->Prev;
117     Вызывает checkSlow(Prev)
118     Записывает в Tail->Next значение Prev->Next
119     Записывает в Prev->Next значение Node
120     Записывает в Node значение Prev
127   Если (CurrentState & IsLockedFlag)
129     Если (State.compare_exchange_weak(CurrentState, CurrentState & ~IsQueueLockedFlag, std::memory_order_release, std::memory_order_acquire))
131       Завершает вызов без значения
133     Переходит к следующей итерации — continue;
137   Объявляет — FWordMutexQueueNode* Head = Tail->Next;
140   Если (FWordMutexQueueNode* NewHead = Head->Next; NewHead == Head)
144     Если (!State.compare_exchange_strong(CurrentState, CurrentState & IsLockedFlag, std::memory_order_release, std::memory_order_acquire))
146       Переходит к следующей итерации — continue;
149   Иначе
152     Вызывает checkSlow(NewHead)
153     Записывает в NewHead->Prev значение nullptr
154     Записывает в Tail->Next значение NewHead
157     Вызывает State.fetch_and(~IsQueueLockedFlag, std::memory_order_release)
161   Вызывает Head->Event.Notify()
162   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1188693"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/Audio/LogAudioCore.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioCore,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1188694"></a>

## Audio::FSimpleWaveReader::FSimpleWaveReader

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 9 · function

```
Audio::FSimpleWaveReader::FSimpleWaveReader(TUniquePtr<FArchive> && InInputStream)
```

AST · строки 9–13

```
10 Инициализирует — : InputStream{ MoveTemp(InInputStream) }
12 Записывает в bIsDataValid значение ReadHeader(SampleRate, NumChannels, DataSize)
```

<a id="sym-1188695"></a>

## Audio::FSimpleWaveReader::~FSimpleWaveReader

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 15 · function

```
Audio::FSimpleWaveReader::~FSimpleWaveReader()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1188696"></a>

## Audio::FSimpleWaveReader::SeekToFrame

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 19 · function

```
void Audio::FSimpleWaveReader::SeekToFrame(uint32 FrameIndex) const
```

AST · строки 19–24

```
21 Вызывает check(bIsDataValid)
22 Объявляет — int64 SeekPos = DataStartPos + FrameIndex * NumChannels * sizeof(float);
23 Вызывает InputStream->Seek(SeekPos)
```

<a id="sym-1188697"></a>

## Audio::FSimpleWaveReader::Read

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 26 · function

```
bool Audio::FSimpleWaveReader::Read(TArrayView<const float> OutBuffer,int64 & OutNumSamplesRead) const
```

AST · строки 26–51

```
28 Вызывает check(bIsDataValid)
31 Вызывает check(OutBuffer.Num() % NumChannels == 0)
33 Объявляет — const int64 BufferDataSize = OutBuffer.NumBytes();
35 Вызывает FMemory::Memzero((void*)OutBuffer.GetData(), BufferDataSize)
37 Если (InputStream->AtEnd())
39   Записывает в OutNumSamplesRead значение 0
40   Возвращает true
43 Объявляет — const int64 DataRemainingSize = DataSize - (InputStream->Tell() - DataStartPos);
44 Объявляет — const int64 ReadSize = FMath::Min(BufferDataSize, DataRemainingSize);
46 Вызывает InputStream->Serialize((void*)OutBuffer.GetData(), ReadSize)
48 Записывает в OutNumSamplesRead значение ReadSize / sizeof(float)
50 Возвращает InputStream->AtEnd()
```

<a id="sym-1188698"></a>

## Audio::FSimpleWaveReader::IsDataValid

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 53 · function

```
bool Audio::FSimpleWaveReader::IsDataValid() const
```

AST · строки 53–56

```
55 Возвращает bIsDataValid
```

<a id="sym-1188699"></a>

## Audio::FSimpleWaveReader::GetSampleRate

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 58 · function

```
uint32 Audio::FSimpleWaveReader::GetSampleRate() const
```

AST · строки 58–62

```
60 Вызывает check(bIsDataValid)
61 Возвращает SampleRate
```

<a id="sym-1188700"></a>

## Audio::FSimpleWaveReader::GetNumChannels

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 64 · function

```
uint16 Audio::FSimpleWaveReader::GetNumChannels() const
```

AST · строки 64–68

```
66 Вызывает check(bIsDataValid)
67 Возвращает NumChannels
```

<a id="sym-1188701"></a>

## Audio::FSimpleWaveReader::GetNumSamples

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 70 · function

```
uint32 Audio::FSimpleWaveReader::GetNumSamples() const
```

AST · строки 70–74

```
72 Вызывает check(bIsDataValid)
73 Возвращает DataSize / sizeof(float)
```

<a id="sym-1188702"></a>

## Audio::FSimpleWaveReader::ReadHeader

Source/Runtime/Core/Private/Audio/SimpleWaveReader.cpp, строка 76 · function

```
bool Audio::FSimpleWaveReader::ReadHeader(uint32 & OutSampleRate,uint16 & OutNumChannels,uint32 & OutDataSize)
```

AST · строки 76–170

```
78 Вызывает InputStream->Seek(0)
80 Объявляет — int32 ID;
81 Операция — *InputStream << ID
82 Если (ID != 'FFIR')
84   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Unexpected Format: Expected 'RIFF'", __func__)
85   Возвращает false
88 Объявляет — int32 RiffChunkSize = 0;
89 Операция — *InputStream << RiffChunkSize
91 Операция — *InputStream << ID
93 Если (ID != 'EVAW')
95   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Unexpected Format - Expected 'WAVE', was '%s'", __func__, (ANSICHAR*)&ID)
96   Возвращает false
99 Операция — *InputStream << ID
100 Если (ID != ' tmf')
102   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Unexpected chunk - Expected 'fmt ', was '%s'", __func__, (ANSICHAR*)&ID)
103   Возвращает false
106 Объявляет — FWaveFormatEx Fmt = { 0 };
107 Объявляет — int32 FmtSize = sizeof(Fmt);
108 Операция — *InputStream << FmtSize
109 Вызывает InputStream->Serialize((void*)&Fmt, FmtSize)
111 Объявляет — uint16 NumBitsPerSample = sizeof(float) * 8;
112 Если (Fmt.NumBitsPerSample != NumBitsPerSample)
114   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Expected NumBitsPerSample to be %d was %d", __func__, NumBitsPerSample, Fmt.NumBitsPerSample)
115   Возвращает false
118 Объявляет — uint16 BlockAlign = (uint16)(Fmt.NumBitsPerSample * Fmt.NumChannels) / 8;
119 Если (Fmt.BlockAlign != BlockAlign)
121   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Expected BlockAlign to be %d was %d", __func__, BlockAlign, Fmt.BlockAlign)
122   Возвращает false
125 Объявляет — uint32 AverageBytesPerSec = Fmt.BlockAlign * Fmt.NumSamplesPerSec;
126 Если (Fmt.AverageBytesPerSec != AverageBytesPerSec)
128   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Expected AverageBytesPerSec to be %d was %d", __func__, AverageBytesPerSec, Fmt.AverageBytesPerSec)
129   Возвращает false
132 Если (Fmt.FormatTag != EFormatType::IEEE_FLOAT)
134   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Expected FormatTag to be %d was %d", __func__, EFormatType::IEEE_FLOAT, Fmt.FormatTag)
135   Возвращает false
138 Операция — *InputStream << ID
139 Если (ID != 'atad')
141   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Unexpected chunk - expected 'data', was '%s'", __func__, (ANSICHAR*)&ID)
142   Возвращает false
145 Операция — *InputStream << OutDataSize
147 Если (OutDataSize == 0)
149   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: File contains no wav data", __func__)
150   Возвращает false
153 Если (Fmt.NumSamplesPerSec == 0)
155   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Invalid Sample Rate %d", __func__, Fmt.NumSamplesPerSec)
156   Возвращает false
159 Если (Fmt.NumChannels == 0)
161   Вызывает UE_LOGF(LogAudioCore, Error, "[%s]: Invalid Num Channels %d", __func__, Fmt.NumChannels)
162   Возвращает false
165 Записывает в OutSampleRate значение Fmt.NumSamplesPerSec
166 Записывает в OutNumChannels значение Fmt.NumChannels
168 Записывает в DataStartPos значение InputStream->Tell()
169 Возвращает true
```

<a id="sym-1188703"></a>

## Audio::FSimpleWaveWriter::FSimpleWaveWriter

Source/Runtime/Core/Private/Audio/SimpleWaveWriter.cpp, строка 7 · function

```
Audio::FSimpleWaveWriter::FSimpleWaveWriter(TUniquePtr<FArchive> && InOutputStream,int32 InSampleRate,int32 InNumChannels,bool bInUpdateHeaderAfterEveryWrite)
```

AST · строки 7–12

```
8 Инициализирует — : OutputStream{ MoveTemp(InOutputStream) } , bUpdateHeaderAfterEveryWrite{ bInUpdateHeaderAfterEveryWrite }
11 Вызывает WriteHeader(InSampleRate, InNumChannels)
```

<a id="sym-1188704"></a>

## Audio::FSimpleWaveWriter::~FSimpleWaveWriter

Source/Runtime/Core/Private/Audio/SimpleWaveWriter.cpp, строка 14 · function

```
Audio::FSimpleWaveWriter::~FSimpleWaveWriter()
```

Передаёт управление UpdateHeader без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает UpdateHeader()
```

<a id="sym-1188705"></a>

## Audio::FSimpleWaveWriter::Write

Source/Runtime/Core/Private/Audio/SimpleWaveWriter.cpp, строка 19 · function

```
void Audio::FSimpleWaveWriter::Write(TArrayView<const float> InBuffer)
```

AST · строки 19–27

```
21 Вызывает OutputStream->Serialize((void*)InBuffer.GetData(), InBuffer.GetTypeSize() * InBuffer.Num())
23 Если (bUpdateHeaderAfterEveryWrite)
25   Вызывает UpdateHeader()
```

<a id="sym-1188706"></a>

## Audio::FSimpleWaveWriter::UpdateHeader

Source/Runtime/Core/Private/Audio/SimpleWaveWriter.cpp, строка 29 · function

```
void Audio::FSimpleWaveWriter::UpdateHeader()
```

AST · строки 29–47

```
32 Объявляет — static const int32 HeaderSize = sizeof(FWaveFormatEx) + sizeof(int32) + sizeof(int32) + sizeof(int32) + sizeof(int32) + sizeof(int32);
34 Объявляет — int32 WritePos = (uint32)OutputStream->Tell();
37 Вызывает OutputStream->Seek(DataSizePos)
38 Объявляет — int32 DataSize = WritePos - DataSizePos - 4;
39 Операция — *OutputStream << DataSize
42 Вызывает OutputStream->Seek(RiffSizePos)
43 Объявляет — int32 RiffSize = HeaderSize + DataSize - 4;
44 Операция — *OutputStream << RiffSize
46 Вызывает OutputStream->Seek(WritePos)
```

<a id="sym-1188707"></a>

## Audio::FSimpleWaveWriter::WriteHeader

Source/Runtime/Core/Private/Audio/SimpleWaveWriter.cpp, строка 49 · function

```
void Audio::FSimpleWaveWriter::WriteHeader(int32 InSampleRate,int32 InNumChannels)
```

AST · строки 49–79

```
51 Объявляет — FWaveFormatEx Fmt = { 0 };
52 Записывает в Fmt.NumChannels значение (uint16)InNumChannels
53 Записывает в Fmt.NumSamplesPerSec значение InSampleRate
54 Записывает в Fmt.NumBitsPerSample значение sizeof(float) * 8
55 Записывает в Fmt.BlockAlign значение (uint16)((Fmt.NumBitsPerSample * InNumChannels) / 8)
56 Записывает в Fmt.AverageBytesPerSec значение Fmt.BlockAlign * InSampleRate
57 Записывает в Fmt.FormatTag значение EFormatType::IEEE_FLOAT
59 Объявляет — int32 ID = 'FFIR';
60 Операция — *OutputStream << ID
61 Записывает в RiffSizePos значение (int32)OutputStream->Tell()
62 Объявляет — int32 RiffChunkSize = 0;
63 Операция — *OutputStream << RiffChunkSize
65 Записывает в ID значение 'EVAW'
66 Операция — *OutputStream << ID
68 Записывает в ID значение ' tmf'
69 Операция — *OutputStream << ID
70 Объявляет — int32 FmtSize = sizeof(Fmt);
71 Операция — *OutputStream << FmtSize
72 Вызывает OutputStream->Serialize((void*)&Fmt, FmtSize)
74 Записывает в ID значение 'atad'
75 Операция — *OutputStream << ID
76 Записывает в DataSizePos значение (int32)OutputStream->Tell()
77 Объявляет — int32 DataChunkSize = 0;
78 Операция — *OutputStream << DataChunkSize
```

<a id="sym-1188708"></a>

## AutoRTFM::Testing::InterceptExternAPIs

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMTestingUE.cpp, строка 21 · function

```
void AutoRTFM::Testing::InterceptExternAPIs(TFunction<void (autortfm_extern_api &)> Intercept)
```

AST · строки 21–26

```
23 Ветка препроцессора — #if UE_AUTORTFM
24   Записывает в GInterceptExternAPIsForTesting значение Intercept
```

<a id="sym-1188709"></a>

## AutoRTFM::Testing::PrintCallstackOnCrash

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMTestingUE.cpp, строка 28 · function

```
void AutoRTFM::Testing::PrintCallstackOnCrash()
```

AST · строки 28–59

```
32 Записывает в GIsGuarded значение true
34 Вызывает OnCrash([](const FCrashInfo& Info) { static constexpr uint32 MaxCallstackDepth = 256; uint64 Callstack[MaxCallstackDepth] = {}; uint32 NumFrames = FPlatformStackWalk::CaptureStackBackTrace(Callstack, MaxCallstackDepth); uint64* Frames = Callstack; for (uint32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++) { if (Frames[FrameIndex] == reinterpret_cast<uint64>(Info.ProgramCounter)) { Frames += FrameIndex; NumFrames -= FrameIndex; break; } } fprintf(stderr, "=== Critical error: %s ===\n", Info.Kind); for (uint32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++) { static constexpr uint32 StringSize = 1024; char String[StringSize] = {}; FPlatformStackWalk::ProgramCounterToHumanReadableString( static_cast<int32>(FrameIndex), Frames[FrameIndex], String, StringSize); fprintf(stderr, "%s\n", String); } })
```

<a id="sym-1188710"></a>

## AutoRTFM::Testing::PrintCallstackOnCrash::__anon9d5893d60102

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMTestingUE.cpp, строка 35 · function

```
AutoRTFM::Testing::PrintCallstackOnCrash::__anon9d5893d60102(const FCrashInfo& Info)
```

Лямбда AST · строки 35–58

```
34 Захват лямбды — []
36 Объявляет — static constexpr uint32 MaxCallstackDepth = 256;
37 Объявляет — uint64 Callstack[MaxCallstackDepth] = {};
38 Объявляет — uint32 NumFrames = FPlatformStackWalk::CaptureStackBackTrace(Callstack, MaxCallstackDepth);
39 Объявляет — uint64* Frames = Callstack;
40 Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
42   Если (Frames[FrameIndex] == reinterpret_cast<uint64>(Info.ProgramCounter))
44     Обновляет Frames операцией += с FrameIndex
45     Обновляет NumFrames операцией -= с FrameIndex
46     Выходит из ближайшего цикла или switch — break;
49 Вызывает fprintf(stderr, "=== Critical error: %s ===\n", Info.Kind)
50 Цикл — for (uint32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
52   Объявляет — static constexpr uint32 StringSize = 1024;
53   Объявляет — char String[StringSize] = {};
54   Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( static_cast<int32>(FrameIndex), Frames[FrameIndex], String, StringSize)
56   Вызывает fprintf(stderr, "%s\n", String)
```

<a id="sym-1188711"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogAutoRTFM)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1188712"></a>

## AutoRTFM::__anon518ce3f80111::IsDisable

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 35 · function

```
bool AutoRTFM::__anon518ce3f80111::IsDisable(const FString & String)
```

AST · строки 35–38

```
37 Возвращает String == "disable" || String == "disabled" || String == "false" || String == "off" || String == "0"
```

<a id="sym-1188713"></a>

## AutoRTFM::__anon518ce3f80111::IsEnable

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 40 · function

```
bool AutoRTFM::__anon518ce3f80111::IsEnable(const FString & String)
```

AST · строки 40–43

```
42 Возвращает String == "enable" || String == "enabled" || String == "true" || String == "on" || String == "1"
```

<a id="sym-1188714"></a>

## AutoRTFM::__anon518ce3f80111::OnAutoRTFMRuntimeEnabledChanged

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 45 · function

```
void AutoRTFM::__anon518ce3f80111::OnAutoRTFMRuntimeEnabledChanged()
```

AST · строки 45–50

```
47 Объявляет — const bool bEnabled = AutoRTFM::ForTheRuntime::IsAutoRTFMRuntimeEnabled();
48 Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM: %ls", bEnabled ? TEXT("enabled") : TEXT("disabled"))
49 Вызывает FGenericCrashContext::SetGameData(TEXT("IsAutoRTFMRuntimeEnabled"), bEnabled ? TEXT("true") : TEXT("false"))
```

<a id="sym-1188715"></a>

## AutoRTFM::__anon518ce3f80111::OnAutoRTFMRetryTransactionsChanged

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 52 · function

```
void AutoRTFM::__anon518ce3f80111::OnAutoRTFMRetryTransactionsChanged()
```

AST · строки 52–67

```
54 Объявляет — AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState Value = AutoRTFM::ForTheRuntime::GetRetryTransaction();
55 Выбор ветви — switch (Value)
57   Ветка AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState::NoRetry
58     Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Retry Transactions: disabled")
59     Возвращает FGenericCrashContext::SetGameData(TEXT("AutoRTFMRetryTransactionState"), TEXT("NoRetry"))
60   Ветка AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState::RetryNonNested
61     Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Retry Transactions: retry-non-nested")
62     Возвращает FGenericCrashContext::SetGameData(TEXT("AutoRTFMRetryTransactionState"), TEXT("RetryNonNested"))
63   Ветка AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState::RetryNestedToo
64     Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Retry Transactions: retry-nested-too")
65     Возвращает FGenericCrashContext::SetGameData(TEXT("AutoRTFMRetryTransactionState"), TEXT("RetryNestedToo"))
```

<a id="sym-1188716"></a>

## AutoRTFM::__anon518ce3f80111::OnAutoRTFMSanitizerModeChanged

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 70 · function

```
void AutoRTFM::__anon518ce3f80111::OnAutoRTFMSanitizerModeChanged()
```

AST · строки 70–84

```
72 Выбор ветви — switch (AutoRTFM::Sanitizer::GetMode())
74   Ветка AutoRTFM::Sanitizer::EMode::Disabled
75     Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Sanitizer: disabled")
76     Возвращает FGenericCrashContext::SetGameData(TEXT("AutoRTFMSanitizerMode"), TEXT("Disabled"))
77   Ветка AutoRTFM::Sanitizer::EMode::Warn
78     Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Sanitizer: enabled as warning")
79     Возвращает FGenericCrashContext::SetGameData(TEXT("AutoRTFMSanitizerMode"), TEXT("Warn"))
80   Ветка AutoRTFM::Sanitizer::EMode::Error
81     Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Sanitizer: enabled as error")
82     Возвращает FGenericCrashContext::SetGameData(TEXT("AutoRTFMSanitizerMode"), TEXT("Enabled"))
```

<a id="sym-1188717"></a>

## AutoRTFM::__anon518ce3f80111::OnAutoRTFMSanitizerRecordClosedWriteCallstacksChanged

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 86 · function

```
void AutoRTFM::__anon518ce3f80111::OnAutoRTFMSanitizerRecordClosedWriteCallstacksChanged()
```

AST · строки 86–90

```
88 Вызывает UE_LOGF(LogAutoRTFM, Log, "AutoRTFM Sanitizer: %ls recording of closed write callstacks", AutoRTFM::Sanitizer::RecordClosedWriteCallstacks() ? TEXT("enabled") : TEXT("disabled"))
```

<a id="sym-1188718"></a>

## AutoRTFM::__anon518ce3f80111::__anon518ce3f80202

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 99 · function

```
AutoRTFM::__anon518ce3f80111::__anon518ce3f80202(IConsoleVariable* Variable)
```

Лямбда AST · строки 99–136

```
98 Захват лямбды — []
100 Объявляет — FString Value = Variable->GetString().ToLower();
101 Если (Value == "default")
103   Завершает вызов без значения
105 Если (Value == "forceon")
107   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_ForcedEnabled)
108   Завершает вызов без значения
110 Если (Value == "forceoff")
112   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_ForcedDisabled)
113   Завершает вызов без значения
115 Если (Value == "1")
117   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_Enabled)
118   Завершает вызов без значения
120 Если (Value == "0")
122   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_Disabled)
123   Завершает вызов без значения
125 Если (Value == "2")
127   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_ForcedDisabled)
128   Завершает вызов без значения
130 Если (Value == "3")
132   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::AutoRTFM_ForcedEnabled)
133   Завершает вызов без значения
135 Вызывает UE_LOGF(LogAutoRTFM, Fatal, "'AutoRTFMRuntimeEnabled' CVar was set to '%ls' which is not one of 'ForceOn', 'ForceOff', 'On', or 'Off'!", *Value)
```

<a id="sym-1188719"></a>

## AutoRTFM::__anon518ce3f80111::__anon518ce3f80302

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 145 · function

```
AutoRTFM::__anon518ce3f80111::__anon518ce3f80302(IConsoleVariable* Variable)
```

Лямбда AST · строки 145–163

```
144 Захват лямбды — []
146 Объявляет — FString Value = Variable->GetString().ToLower();
147 Если (Value == "default")
149   Завершает вызов без значения
151 Если (Value == "crash")
153   Вызывает AutoRTFM::ForTheRuntime::SetInternalAbortAction(AutoRTFM::ForTheRuntime::EAutoRTFMInternalAbortActionState::Crash)
154   Завершает вызов без значения
156 Если (Value == "abort")
158   Вызывает AutoRTFM::ForTheRuntime::SetInternalAbortAction(AutoRTFM::ForTheRuntime::EAutoRTFMInternalAbortActionState::Abort)
159   Завершает вызов без значения
161 Вызывает UE_LOGF(LogAutoRTFM, Fatal, "'AutoRTFMInternalAbortAction' CVar was set to '%ls' which is not one of 'Crash' or 'Abort'!", *Value)
```

<a id="sym-1188720"></a>

## AutoRTFM::__anon518ce3f80111::__anon518ce3f80402

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 171 · function

```
AutoRTFM::__anon518ce3f80111::__anon518ce3f80402(IConsoleVariable* Variable)
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — []
172 Объявляет — const AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState Value = static_cast<AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState>(Variable->GetInt());
173 Вызывает AutoRTFM::ForTheRuntime::SetRetryTransaction(Value)
```

<a id="sym-1188721"></a>

## AutoRTFM::__anon518ce3f80111::__anon518ce3f80502

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 184 · function

```
AutoRTFM::__anon518ce3f80111::__anon518ce3f80502(IConsoleVariable* Variable)
```

Лямбда AST · строки 184–202

```
183 Захват лямбды — []
185 Объявляет — FString Value = Variable->GetString().ToLower();
186 Если (IsDisable(Value))
188   Вызывает AutoRTFM::Sanitizer::SetMode(AutoRTFM::Sanitizer::EMode::Disabled)
189   Завершает вызов без значения
191 Если (Value == "warn")
193   Вызывает AutoRTFM::Sanitizer::SetMode(AutoRTFM::Sanitizer::EMode::Warn)
194   Завершает вызов без значения
196 Если (Value == "error" || IsEnable(Value))
198   Вызывает AutoRTFM::Sanitizer::SetMode(AutoRTFM::Sanitizer::EMode::Error)
199   Завершает вызов без значения
201 Вызывает UE_LOGF(LogAutoRTFM, Fatal, "'AutoRTFMSanitizerMode' CVar was set to '%ls' which is not one of 'disable', 'warn' or 'error'!", *Value)
```

<a id="sym-1188722"></a>

## AutoRTFM::__anon518ce3f80111::__anon518ce3f80602

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 211 · function

```
AutoRTFM::__anon518ce3f80111::__anon518ce3f80602(IConsoleVariable* Variable)
```

Лямбда AST · строки 211–224

```
210 Захват лямбды — []
212 Объявляет — FString Value = Variable->GetString().ToLower();
213 Если (IsDisable(Value))
215   Вызывает AutoRTFM::Sanitizer::SetRecordClosedWriteCallstacks(false)
216   Завершает вызов без значения
218 Если (IsEnable(Value))
220   Вызывает AutoRTFM::Sanitizer::SetRecordClosedWriteCallstacks(true)
221   Завершает вызов без значения
223 Вызывает UE_LOGF(LogAutoRTFM, Fatal, "'AutoRTFMSanitizerRecordWriteCallstacks' CVar was set to '%ls' which is not one of 'enable' or 'disable'!", *Value)
```

<a id="sym-1188723"></a>

## AutoRTFM::__anon518ce3f80111::__anon518ce3f80702

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 234 · function

```
AutoRTFM::__anon518ce3f80111::__anon518ce3f80702(IConsoleVariable* Variable)
```

Лямбда AST · строки 234–237

```
233 Захват лямбды — []
235 Объявляет — const float Value = Variable->GetFloat();
236 Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMEnabledProbability(Value)
```

<a id="sym-1188724"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMIsSeverityActive

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 241 · function

```
bool AutoRTFM::__anon518ce3f80111::AutoRTFMIsSeverityActive(autortfm_log_severity Severity)
```

AST · строки 241–256

```
243 Выбор ветви — switch (Severity)
245   Ветка autortfm_log_verbose
246     Возвращает UE_LOG_ACTIVE(LogAutoRTFM, Verbose)
247   Ветка autortfm_log_info
248     Возвращает UE_LOG_ACTIVE(LogAutoRTFM, Display)
249   Ветка autortfm_log_warn
250     Возвращает UE_LOG_ACTIVE(LogAutoRTFM, Warning)
251   Ветка autortfm_log_error
252     Возвращает UE_LOG_ACTIVE(LogAutoRTFM, Error)
253   Ветка autortfm_log_fatal
254     Возвращает UE_LOG_ACTIVE(LogAutoRTFM, Fatal)
```

<a id="sym-1188725"></a>

## AutoRTFM::__anon518ce3f80111::FmtToTChar

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 259 · function

```
UE_AUTORTFM_ALWAYS_OPEN_NO_MEMORY_VALIDATION TStringConversion<TStringConvert<UTF8CHAR,TCHAR>,128> AutoRTFM::__anon518ce3f80111::FmtToTChar(const char * Format,va_list Args)
```

AST · строки 259–280

```
261 Объявляет — static constexpr size_t InlineBufferLength = 256;
262 Объявляет — char InlineBuffer[InlineBufferLength];
264 Объявляет — va_list Args2;
265 Вызывает va_copy(Args2, Args)
266 Объявляет — int Count = vsnprintf(InlineBuffer, InlineBufferLength, Format, Args);
268 Если (Count < InlineBufferLength)
270   Вызывает va_end(Args2)
271   Возвращает StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(InlineBuffer))
273 Иначе
275   Объявляет — std::unique_ptr<char[]> Buffer{new char[Count+1]};
276   Вызывает vsnprintf(Buffer.get(), Count+1, Format, Args2)
277   Вызывает va_end(Args2)
278   Возвращает StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(Buffer.get()))
```

<a id="sym-1188726"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMLogV

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 283 · function

```
UE_AUTORTFM_ALWAYS_OPEN_NO_MEMORY_VALIDATION void AutoRTFM::__anon518ce3f80111::AutoRTFMLogV(const char * File,int Line,void * ProgramCounter,autortfm_log_severity Severity,const char * Format,va_list Args)
```

AST · строки 283–320

```
285 Ветка препроцессора — #if !NO_LOGGING
286   Если (!AutoRTFMIsSeverityActive(Severity))
288     Завершает вызов без значения
291   Объявляет — static ::UE::Logging::Private::FStaticBasicLogDynamicData DynamicData;
292   Объявляет — UE::Logging::Private::TStaticBasicLogRecord<TCHAR> Record( /* Format */ TEXT("%s"), /* File */ File, /* Line */ Line, /* DynamicData */ &DynamicData );
299   Объявляет — auto Message = FmtToTChar(Format, Args);
301   Выбор ветви — switch (Severity)
303     Ветка autortfm_log_verbose
304       Вызывает UE::Logging::Private::BasicLog<ELogVerbosity::Verbose>(Record, &LogAutoRTFM, Message.Get())
305       Выходит из ближайшего цикла или switch — break;
306     Ветка autortfm_log_info
307       Вызывает UE::Logging::Private::BasicLog<ELogVerbosity::Display>(Record, &LogAutoRTFM, Message.Get())
308       Выходит из ближайшего цикла или switch — break;
309     Ветка autortfm_log_warn
310       Вызывает UE::Logging::Private::BasicLog<ELogVerbosity::Warning>(Record, &LogAutoRTFM, Message.Get())
311       Выходит из ближайшего цикла или switch — break;
312     Ветка autortfm_log_error
313       Вызывает UE::Logging::Private::BasicLog<ELogVerbosity::Error>(Record, &LogAutoRTFM, Message.Get())
314       Выходит из ближайшего цикла или switch — break;
315     Ветка autortfm_log_fatal
316       Вызывает UE::Logging::Private::BasicFatalLogWithProgramCounter(Record, &LogAutoRTFM, ProgramCounter, Message.Get())
317       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1188727"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMLogf

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 322 · function

```
void AutoRTFM::__anon518ce3f80111::AutoRTFMLogf(const char * File,int Line,void * ProgramCounter,autortfm_log_severity Severity,const char * Format,...)
```

AST · строки 322–328

```
324 Объявляет — va_list Args;
325 Вызывает va_start(Args, Format)
326 Вызывает AutoRTFMLogV(File, Line, ProgramCounter, Severity, Format, Args)
327 Вызывает va_end(Args)
```

<a id="sym-1188728"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMCaptureCallstack

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 330 · function

```
size_t AutoRTFM::__anon518ce3f80111::AutoRTFMCaptureCallstack(size_t MaxCount,autortfm_callstack_frame * StackOut)
```

AST · строки 330–333

```
332 Возвращает FPlatformStackWalk::CaptureStackBackTrace(StackOut, static_cast<uint32>(MaxCount))
```

<a id="sym-1188729"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMLogCallstack

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 335 · function

```
void AutoRTFM::__anon518ce3f80111::AutoRTFMLogCallstack(autortfm_log_severity Severity,size_t Count,autortfm_callstack_frame const * Stack)
```

AST · строки 335–346

```
337 Ветка препроцессора — #if !NO_LOGGING
338   Цикл — for (size_t CurrentDepth = 0; CurrentDepth < Count; CurrentDepth++)
340     Объявляет — static constexpr size_t StringSize = 1024;
341     Объявляет — ANSICHAR String[StringSize] {'\0'};
342     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(CurrentDepth, Stack[CurrentDepth], String, StringSize)
343     Вызывает AutoRTFMLogf(/* File */ nullptr, /* Line */ 0, /* ProgramCounter */ nullptr, Severity, "%s", String)
```

<a id="sym-1188730"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMLogWithCallstack

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 349 · function

```
UE_AUTORTFM_ALWAYS_OPEN_NO_MEMORY_VALIDATION void AutoRTFM::__anon518ce3f80111::AutoRTFMLogWithCallstack(void * ProgramCounter,autortfm_log_severity Severity,const char * Format,va_list Args)
```

AST · строки 349–379

```
351 Ветка препроцессора — #if !NO_LOGGING
352   Если (!AutoRTFMIsSeverityActive(Severity))
354     Завершает вызов без значения
357   Вызывает AutoRTFMLogV(/* File */ nullptr, /* Line */ 0, ProgramCounter, Severity, Format, Args)
358   Объявляет — constexpr uint32 MaxBacktrace = 512;
359   Объявляет — uint64 Backtrace[MaxBacktrace];
360   Объявляет — uint32 Count = FPlatformStackWalk::CaptureStackBackTrace(Backtrace, MaxBacktrace);
361   Объявляет — uint32 NumFramesToSkip = 2;
362   Если (ProgramCounter)
364     Цикл — for (uint32 I = 0; I < Count; I++)
366       Если (Backtrace[I] == static_cast<uint64>(reinterpret_cast<uintptr_t>(ProgramCounter)))
368         Записывает в NumFramesToSkip значение I
369         Выходит из ближайшего цикла или switch — break;
374   Если (Count > NumFramesToSkip)
376     Вызывает AutoRTFMLogCallstack(Severity, Count - NumFramesToSkip, Backtrace + NumFramesToSkip)
```

<a id="sym-1188731"></a>

## AutoRTFM::__anon518ce3f80111::AutoRTFMEnsureFailure

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 382 · function

```
UE_AUTORTFM_ALWAYS_OPEN_NO_MEMORY_VALIDATION void AutoRTFM::__anon518ce3f80111::AutoRTFMEnsureFailure(const char * File,int Line,void * ProgramCounter,const char * Condition,const char * Format,va_list Args)
```

AST · строки 382–392

```
384 Ветка препроцессора — #if DO_ENSURE
385   Если (Format == nullptr)
387     Записывает в Format значение ""
389   Вызывает FDebug::DumpStackTraceToLog(TEXT("AutoRTFM backtrace"), ELogVerbosity::Error)
390   Вызывает FDebug::EnsureFailed(Condition, File, Line, ProgramCounter, FmtToTChar(Format, Args).Get())
```

<a id="sym-1188732"></a>

## AutoRTFM::LLM_DEFINE_TAG

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 396 · prototype

```
AutoRTFM::LLM_DEFINE_TAG(AutoRTFM)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1188733"></a>

## AutoRTFM::AutoRTFMAllocate

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 401 · function

```
void * AutoRTFM::AutoRTFMAllocate(size_t Size,size_t Alignment)
```

AST · строки 401–405

```
403 Вызывает LLM_SCOPE_BYTAG(AutoRTFM)
404 Возвращает FMemory::Malloc(Size, Alignment)
```

<a id="sym-1188734"></a>

## AutoRTFM::AutoRTFMReallocate

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 407 · function

```
void * AutoRTFM::AutoRTFMReallocate(void * Pointer,size_t Size,size_t Alignment,size_t PreviousSize)
```

AST · строки 407–412

```
409 Операция — (void) PreviousSize
410 Вызывает LLM_SCOPE_BYTAG(AutoRTFM)
411 Возвращает FMemory::Realloc(Pointer, Size, Alignment)
```

<a id="sym-1188735"></a>

## AutoRTFM::AutoRTFMAllocateZeroed

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 414 · function

```
void * AutoRTFM::AutoRTFMAllocateZeroed(size_t Size,size_t Alignment)
```

AST · строки 414–418

```
416 Вызывает LLM_SCOPE_BYTAG(AutoRTFM)
417 Возвращает FMemory::MallocZeroed(Size, Alignment)
```

<a id="sym-1188736"></a>

## AutoRTFM::AutoRTFMFree

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 420 · function

```
void AutoRTFM::AutoRTFMFree(void * Pointer,size_t Size)
```

AST · строки 420–425

```
422 Операция — (void) Size
423 Вызывает LLM_SCOPE_BYTAG(AutoRTFM)
424 Вызывает FMemory::Free(Pointer)
```

<a id="sym-1188737"></a>

## AutoRTFM::InitializeForUE

Source/Runtime/Core/Private/AutoRTFM/AutoRTFMUE.cpp, строка 427 · function

```
void AutoRTFM::InitializeForUE(RollbackWriteFn RollbackWrite)
```

AST с фрагментами · строки 427–465

```
429 Объявляет — AutoRTFM::FExternAPI ExternAPI { .Allocate = AutoRTFMAllocate, .Reallocate = AutoRTFMReallocate, .AllocateZeroed = AutoRTFMAllocateZeroed, .Free = AutoRTFMFree, .Log = AutoRTFMLogV, .LogWithCallstack = AutoRTFMLogWithCallstack, .EnsureFailure = AutoRTFMEnsureFailure, .IsLogActive = AutoRTFMIsSeverityActive, .CaptureCallstack = AutoRTFMCaptureCallstack, .LogCallstack = AutoRTFMLogCallstack, .OnRuntimeEnabledChanged = OnAutoRTFMRuntimeEnabledChanged, .OnRetryTransactionsChanged = OnAutoRTFMRetryTransactionsChanged, #if AUTORTFM_SANITIZER .OnSanitizerModeChanged = OnAutoRTFMSanitizerModeChanged, .OnSanitizerRecordClosedWriteCallstacksChanged = OnAutoRTFMSanitizerRecordClosedWriteCallstacksChanged, #endif .RollbackWrite = RollbackWrite, };
450 Если (GInterceptExternAPIsForTesting.IsSet())
452   Вызывает GInterceptExternAPIsForTesting(ExternAPI)
455 Вызывает AutoRTFM::Initialize(ExternAPI)
459 Вызывает OnAutoRTFMRuntimeEnabledChanged()
460 Вызывает OnAutoRTFMRetryTransactionsChanged()
461 Ветка препроцессора — #if AUTORTFM_SANITIZER
462   Вызывает OnAutoRTFMSanitizerModeChanged()
463   Вызывает OnAutoRTFMSanitizerRecordClosedWriteCallstacksChanged()
```

<a id="sym-1188738"></a>

## UE::Color::PreloadWorkingColorSpace

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 15 · function

```
void UE::Color::PreloadWorkingColorSpace()
```

AST · строки 15–53

```
17 Если (bIsWorkingColorSpaceReadyForUse)
19   Завершает вызов без значения
23 Если (GConfig != nullptr)
25   Вызывает check(GConfig->IsReadyForUse())
27   Объявляет — int32 LoadedChromaticities = 0;
28   Объявляет — TStaticArray<FVector2d, 4> Chromaticities;
29   Обновляет LoadedChromaticities операцией += с static_cast<int32>(GConfig->GetVector2D(TEXT("/Script/Engine.RendererSettings"), TEXT("RedChromaticityCoordinate"), Chromaticities[0], GEngineIni))
30   Обновляет LoadedChromaticities операцией += с static_cast<int32>(GConfig->GetVector2D(TEXT("/Script/Engine.RendererSettings"), TEXT("GreenChromaticityCoordinate"), Chromaticities[1], GEngineIni))
31   Обновляет LoadedChromaticities операцией += с static_cast<int32>(GConfig->GetVector2D(TEXT("/Script/Engine.RendererSettings"), TEXT("BlueChromaticityCoordinate"), Chromaticities[2], GEngineIni))
32   Обновляет LoadedChromaticities операцией += с static_cast<int32>(GConfig->GetVector2D(TEXT("/Script/Engine.RendererSettings"), TEXT("WhiteChromaticityCoordinate"), Chromaticities[3], GEngineIni))
34   Если (LoadedChromaticities == 0)
38   Иначе
38     Если (LoadedChromaticities == 4)
40       Вызывает FColorSpace::SetWorking(FColorSpace(Chromaticities[0], Chromaticities[1], Chromaticities[2], Chromaticities[3]))
42     Иначе
44       Вызывает UE_LOGF(LogCore, Warning, "Working color space in config is missing chromaticities, falling back to sRGB.")
47 Иначе
49   Вызывает UE_LOGF(LogCore, Display, "Working color space in config is not available, falling back to sRGB.")
52 Записывает в bIsWorkingColorSpaceReadyForUse значение true
```

<a id="sym-1188739"></a>

## UE::Color::FColorSpace::GetWorking

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 55 · function

```
const FColorSpace & UE::Color::FColorSpace::GetWorking()
```

Границы Ctags · строки 55–64

```
61 Вызывает UE_CALL_ONCE(PreloadWorkingColorSpace)
63 Возвращает WorkingColorSpace
```

<a id="sym-1188740"></a>

## UE::Color::FColorSpace::SetWorking

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 66 · function

```
void UE::Color::FColorSpace::SetWorking(FColorSpace ColorSpace)
```

AST · строки 66–70

```
68 Записывает в WorkingColorSpace значение MoveTemp(ColorSpace)
69 Записывает в bIsWorkingColorSpaceReadyForUse значение true
```

<a id="sym-1188741"></a>

## UE::Color::FColorSpace::GetSRGB

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 72 · function

```
const FColorSpace & UE::Color::FColorSpace::GetSRGB()
```

Границы Ctags · строки 72–77

```
74 Объявляет — static const FColorSpace ColorSpaceSRGB = FColorSpace(EColorSpace::sRGB);
76 Возвращает ColorSpaceSRGB
```

<a id="sym-1188742"></a>

## UE::Color::FColorSpace::GetRec2020

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 79 · function

```
const FColorSpace & UE::Color::FColorSpace::GetRec2020()
```

Границы Ctags · строки 79–84

```
81 Объявляет — static const FColorSpace ColorSpaceRec2020 = FColorSpace(EColorSpace::Rec2020);
83 Возвращает ColorSpaceRec2020
```

<a id="sym-1188743"></a>

## UE::Color::FColorSpace::GetP3D65

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 86 · function

```
const FColorSpace & UE::Color::FColorSpace::GetP3D65()
```

Границы Ctags · строки 86–91

```
88 Объявляет — static const FColorSpace ColorSpaceP3D65 = FColorSpace(EColorSpace::P3D65);
90 Возвращает ColorSpaceP3D65
```

<a id="sym-1188744"></a>

## UE::Color::IsSRGBChromaticities

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 93 · function

```
bool UE::Color::IsSRGBChromaticities(const TStaticArray<FVector2d,4> & Chromaticities,double Tolerance=1.e-7)
```

AST · строки 93–99

```
95 Возвращает Chromaticities[0].Equals(FVector2d(0.64, 0.33), Tolerance) && Chromaticities[1].Equals(FVector2d(0.30, 0.60), Tolerance) && Chromaticities[2].Equals(FVector2d(0.15, 0.06), Tolerance) && Chromaticities[3].Equals(FVector2d(0.3127, 0.3290), Tolerance)
```

<a id="sym-1188745"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 101 · function

```
UE::Color::FColorSpace::FColorSpace(const FVector2d & InRed,const FVector2d & InGreen,const FVector2d & InBlue,const FVector2d & InWhite)
```

AST · строки 101–112

```
103 Записывает в Chromaticities[0] значение InRed
104 Записывает в Chromaticities[1] значение InGreen
105 Записывает в Chromaticities[2] значение InBlue
106 Записывает в Chromaticities[3] значение InWhite
108 Записывает в bIsSRGB значение IsSRGBChromaticities(Chromaticities)
110 Записывает в RgbToXYZ значение CalcRgbToXYZ()
111 Записывает в XYZToRgb значение RgbToXYZ.Inverse()
```

<a id="sym-1188746"></a>

## UE::Color::FColorSpace::FColorSpace

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 114 · function

```
UE::Color::FColorSpace::FColorSpace(EColorSpace ColorSpaceType)
```

AST · строки 114–120

```
115 Инициализирует — : Chromaticities(MakeChromaticities(ColorSpaceType)) , bIsSRGB(ColorSpaceType == EColorSpace::sRGB)
118 Записывает в RgbToXYZ значение CalcRgbToXYZ()
119 Записывает в XYZToRgb значение RgbToXYZ.Inverse()
```

<a id="sym-1188747"></a>

## UE::Color::FColorSpace::MakeChromaticities

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 122 · function

```
TStaticArray<FVector2d,4> UE::Color::FColorSpace::MakeChromaticities(UE::Color::EColorSpace ColorSpaceType)
```

AST · строки 122–228

```
124 Объявляет — TStaticArray<FVector2d, 4> Chromaticities(InPlace, FVector2d::Zero());
126 Выбор ветви — switch (ColorSpaceType)
128   Ветка EColorSpace::None
130     Выходит из ближайшего цикла или switch — break;
131   Ветка EColorSpace::sRGB
132     Записывает в Chromaticities[0] значение FVector2d(0.64, 0.33)
133     Записывает в Chromaticities[1] значение FVector2d(0.30, 0.60)
134     Записывает в Chromaticities[2] значение FVector2d(0.15, 0.06)
135     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
136     Выходит из ближайшего цикла или switch — break;
137   Ветка EColorSpace::Rec2020
138     Записывает в Chromaticities[0] значение FVector2d(0.708, 0.292)
139     Записывает в Chromaticities[1] значение FVector2d(0.170, 0.797)
140     Записывает в Chromaticities[2] значение FVector2d(0.131, 0.046)
141     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
142     Выходит из ближайшего цикла или switch — break;
143   Ветка EColorSpace::ACESAP0
144     Записывает в Chromaticities[0] значение FVector2d(0.7347, 0.2653)
145     Записывает в Chromaticities[1] значение FVector2d(0.0000, 1.0000)
146     Записывает в Chromaticities[2] значение FVector2d(0.0001, -0.0770)
147     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::ACES_D60)
148     Выходит из ближайшего цикла или switch — break;
149   Ветка EColorSpace::ACESAP1
150     Записывает в Chromaticities[0] значение FVector2d(0.713, 0.293)
151     Записывает в Chromaticities[1] значение FVector2d(0.165, 0.830)
152     Записывает в Chromaticities[2] значение FVector2d(0.128, 0.044)
153     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::ACES_D60)
154     Выходит из ближайшего цикла или switch — break;
155   Ветка EColorSpace::P3DCI
156     Записывает в Chromaticities[0] значение FVector2d(0.680, 0.320)
157     Записывает в Chromaticities[1] значение FVector2d(0.265, 0.690)
158     Записывает в Chromaticities[2] значение FVector2d(0.150, 0.060)
159     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::DCI_CalibrationWhite)
160     Выходит из ближайшего цикла или switch — break;
161   Ветка EColorSpace::P3D65
162     Записывает в Chromaticities[0] значение FVector2d(0.680, 0.320)
163     Записывает в Chromaticities[1] значение FVector2d(0.265, 0.690)
164     Записывает в Chromaticities[2] значение FVector2d(0.150, 0.060)
165     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EColorSpace::REDWideGamut
168     Записывает в Chromaticities[0] значение FVector2d(0.780308, 0.304253)
169     Записывает в Chromaticities[1] значение FVector2d(0.121595, 1.493994)
170     Записывает в Chromaticities[2] значение FVector2d(0.095612, -0.084589)
171     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
172     Выходит из ближайшего цикла или switch — break;
173   Ветка EColorSpace::SonySGamut3
174     Записывает в Chromaticities[0] значение FVector2d(0.730, 0.280)
175     Записывает в Chromaticities[1] значение FVector2d(0.140, 0.855)
176     Записывает в Chromaticities[2] значение FVector2d(0.100, -0.050)
177     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка EColorSpace::SonySGamut3Cine
180     Записывает в Chromaticities[0] значение FVector2d(0.766, 0.275)
181     Записывает в Chromaticities[1] значение FVector2d(0.225, 0.800)
182     Записывает в Chromaticities[2] значение FVector2d(0.089, -0.087)
183     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
184     Выходит из ближайшего цикла или switch — break;
185   Ветка EColorSpace::AlexaWideGamut
186     Записывает в Chromaticities[0] значение FVector2d(0.684, 0.313)
187     Записывает в Chromaticities[1] значение FVector2d(0.221, 0.848)
188     Записывает в Chromaticities[2] значение FVector2d(0.0861, -0.1020)
189     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка EColorSpace::CanonCinemaGamut
192     Записывает в Chromaticities[0] значение FVector2d(0.740, 0.270)
193     Записывает в Chromaticities[1] значение FVector2d(0.170, 1.140)
194     Записывает в Chromaticities[2] значение FVector2d(0.080, -0.100)
195     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка EColorSpace::GoProProtuneNative
198     Записывает в Chromaticities[0] значение FVector2d(0.698448, 0.193026)
199     Записывает в Chromaticities[1] значение FVector2d(0.329555, 1.024597)
200     Записывает в Chromaticities[2] значение FVector2d(0.108443, -0.034679)
201     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
202     Выходит из ближайшего цикла или switch — break;
203   Ветка EColorSpace::PanasonicVGamut
204     Записывает в Chromaticities[0] значение FVector2d(0.730, 0.280)
205     Записывает в Chromaticities[1] значение FVector2d(0.165, 0.840)
206     Записывает в Chromaticities[2] значение FVector2d(0.100, -0.030)
207     Записывает в Chromaticities[3] значение GetWhitePoint(EWhitePoint::CIE1931_D65)
208     Выходит из ближайшего цикла или switch — break;
209   Ветка EColorSpace::PLASA_E1_54
210     Записывает в Chromaticities[0] значение FVector2d(0.7347, 0.2653)
211     Записывает в Chromaticities[1] значение FVector2d(0.1596, 0.8404)
212     Записывает в Chromaticities[2] значение FVector2d(0.0366, 0.0001)
213     Записывает в Chromaticities[3] значение FVector2d(0.4254, 0.4044)
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EColorSpace::ACESCAM16
216     Записывает в Chromaticities[0] значение FVector2d(0.8336, 0.1735)
217     Записывает в Chromaticities[1] значение FVector2d(2.3854, -1.4659)
218     Записывает в Chromaticities[2] значение FVector2d(0.087, -0.125)
219     Записывает в Chromaticities[3] значение FVector2d(0.333, 0.333)
220     Выходит из ближайшего цикла или switch — break;
222   Ветка default
223     Вызывает checkNoEntry()
224     Выходит из ближайшего цикла или switch — break;
227 Возвращает Chromaticities
```

<a id="sym-1188748"></a>

## UE::Color::FColorSpace::CalcRgbToXYZ

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 230 · function

```
FMatrix44d UE::Color::FColorSpace::CalcRgbToXYZ() const
```

AST · строки 230–251

```
232 Объявляет — FMatrix44d Mat = FMatrix44d( FVector3d(Chromaticities[0].X, Chromaticities[0].Y, 1.0 - Chromaticities[0].X - Chromaticities[0].Y), FVector3d(Chromaticities[1].X, Chromaticities[1].Y, 1.0 - Chromaticities[1].X - Chromaticities[1].Y), FVector3d(Chromaticities[2].X, Chromaticities[2].Y, 1.0 - Chromaticities[2].X - Chromaticities[2].Y), FVector3d{0,0,0} );
239 Объявляет — FMatrix44d Inverse = Mat.Inverse();
240 Объявляет — const FVector2d& White = Chromaticities[3];
241 Объявляет — FVector3d WhiteXYZ = FVector3d(White[0] / White[1], 1.0, (1.0f - White[0] - White[1]) / White[1]);
242 Объявляет — FVector3d Scale = Inverse.TransformVector(WhiteXYZ);
244 Цикл — for (unsigned i = 0; i < 3; i++)
246   Обновляет Mat.M[0][i] операцией *= с Scale[0]
247   Обновляет Mat.M[1][i] операцией *= с Scale[1]
248   Обновляет Mat.M[2][i] операцией *= с Scale[2]
250 Возвращает Mat
```

<a id="sym-1188749"></a>

## UE::Color::FColorSpace::Equals

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 253 · function

```
bool UE::Color::FColorSpace::Equals(const FColorSpace & ColorSpace,double Tolerance) const
```

Возвращает результат Equals с аргументами ColorSpace.Chromaticities, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает Equals(ColorSpace.Chromaticities, Tolerance)
```

<a id="sym-1188750"></a>

## UE::Color::FColorSpace::Equals

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 258 · function

```
bool UE::Color::FColorSpace::Equals(const TStaticArray<FVector2d,4> & InChromaticities,double Tolerance) const
```

AST · строки 258–264

```
260 Возвращает Chromaticities[0].Equals(InChromaticities[0], Tolerance) && Chromaticities[1].Equals(InChromaticities[1], Tolerance) && Chromaticities[2].Equals(InChromaticities[2], Tolerance) && Chromaticities[3].Equals(InChromaticities[3], Tolerance)
```

<a id="sym-1188751"></a>

## UE::Color::FColorSpace::IsSRGB

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 266 · function

```
bool UE::Color::FColorSpace::IsSRGB() const
```

AST · строки 266–269

```
268 Возвращает bIsSRGB
```

<a id="sym-1188752"></a>

## UE::Color::FColorSpace::MakeFromColorTemperature

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 271 · function

```
FLinearColor UE::Color::FColorSpace::MakeFromColorTemperature(float Temp) const
```

AST · строки 271–288

```
273 Записывает в Temp значение FMath::Clamp(Temp, 1000.0f, 15000.0f)
276 Объявляет — float u = (0.860117757f + 1.54118254e-4f * Temp + 1.28641212e-7f * Temp * Temp) / (1.0f + 8.42420235e-4f * Temp + 7.08145163e-7f * Temp * Temp);
277 Объявляет — float v = (0.317398726f + 4.22806245e-5f * Temp + 4.20481691e-8f * Temp * Temp) / (1.0f - 2.89741816e-5f * Temp + 1.61456053e-7f * Temp * Temp);
279 Объявляет — float x = 3.0f * u / (2.0f * u - 8.0f * v + 4.0f);
280 Объявляет — float y = 2.0f * v / (2.0f * u - 8.0f * v + 4.0f);
281 Объявляет — float z = 1.0f - x - y;
283 Объявляет — FVector3d XYZ = FVector3d(1.0 / y * x, 1.0, 1.0 / y * z);
284 Объявляет — FVector4d RGB = XYZToRgb.TransformVector(XYZ);
287 Возвращает FLinearColor(FMath::Max(0.0f, (float)RGB.X), FMath::Max(0.0f, (float)RGB.Y), FMath::Max(0.0f, (float)RGB.Z))
```

<a id="sym-1188753"></a>

## UE::Color::FColorSpace::GetLuminance

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 290 · function

```
float UE::Color::FColorSpace::GetLuminance(const FLinearColor & Color) const
```

AST · строки 290–294

```
293 Возвращает Color.R * (float)RgbToXYZ.M[0][1] + Color.G * (float)RgbToXYZ.M[1][1] + Color.B * (float)RgbToXYZ.M[2][1]
```

<a id="sym-1188754"></a>

## UE::Color::FColorSpace::GetLuminanceFactors

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 296 · function

```
FLinearColor UE::Color::FColorSpace::GetLuminanceFactors() const
```

AST · строки 296–299

```
298 Возвращает FLinearColor(RgbToXYZ.GetColumn(1))
```

<a id="sym-1188755"></a>

## UE::Color::FColorSpaceTransform::CalcChromaticAdaptionMatrix

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 302 · function

```
FMatrix44d UE::Color::FColorSpaceTransform::CalcChromaticAdaptionMatrix(FVector3d SourceXYZ,FVector3d TargetXYZ,EChromaticAdaptationMethod Method)
```

AST · строки 302–347

```
304 Объявляет — FMatrix44d XyzToRgb;
306 Если (Method == EChromaticAdaptationMethod::CAT02)
308   Записывает в XyzToRgb значение FMatrix44d( FPlane4d(0.7328, 0.4296, -0.1624, 0.), FPlane4d(-0.7036, 1.6975, 0.0061, 0.), FPlane4d(0.0030, 0.0136, 0.9834, 0.), FPlane4d(0., 0., 0., 1.) ).GetTransposed()
315 Иначе
315   Если (Method == EChromaticAdaptationMethod::Bradford)
317     Записывает в XyzToRgb значение FMatrix44d( FPlane4d(0.8951, 0.2664, -0.1614, 0.), FPlane4d(-0.7502, 1.7135, 0.0367, 0.), FPlane4d(0.0389, -0.0685, 1.0296, 0.), FPlane4d(0., 0., 0., 1.) ).GetTransposed()
324   Иначе
326     Возвращает FMatrix44d::Identity
329 Объявляет — FVector4d SourceRGB = XyzToRgb.TransformVector(SourceXYZ);
330 Объявляет — FVector4d TargetRGB = XyzToRgb.TransformVector(TargetXYZ);
332 Объявляет — FVector4d Scale = FVector4d( TargetRGB.X / SourceRGB.X, TargetRGB.Y / SourceRGB.Y, TargetRGB.Z / SourceRGB.Z, 1.0);
338 Объявляет — FMatrix44d ScaleMat = FMatrix44d::Identity;
339 Записывает в ScaleMat.M[0][0] значение Scale.X
340 Записывает в ScaleMat.M[1][1] значение Scale.Y
341 Записывает в ScaleMat.M[2][2] значение Scale.Z
342 Записывает в ScaleMat.M[3][3] значение Scale.W
344 Объявляет — FMatrix44d RgbToXyz = XyzToRgb.Inverse();
346 Возвращает XyzToRgb * ScaleMat * RgbToXyz
```

<a id="sym-1188756"></a>

## UE::Color::FColorSpaceTransform::GetSRGBToWorkingColorSpace

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 349 · function

```
const FColorSpaceTransform & UE::Color::FColorSpaceTransform::GetSRGBToWorkingColorSpace()
```

Границы Ctags · строки 349–355

```
352 Объявляет — static FColorSpaceTransform CachedTransform = FColorSpaceTransform(FColorSpace::GetSRGB(), FColorSpace::GetWorking());
354 Возвращает CachedTransform
```

<a id="sym-1188757"></a>

## UE::Color::FColorSpaceTransform::GetWorkingColorSpaceToSRGB

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 357 · function

```
const FColorSpaceTransform & UE::Color::FColorSpaceTransform::GetWorkingColorSpaceToSRGB()
```

Границы Ctags · строки 357–363

```
360 Объявляет — static FColorSpaceTransform CachedTransform = FColorSpaceTransform(FColorSpace::GetWorking(), FColorSpace::GetSRGB());
362 Возвращает CachedTransform
```

<a id="sym-1188758"></a>

## UE::Color::CalcColorSpaceTransformMatrix

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 365 · function

```
FMatrix44d UE::Color::CalcColorSpaceTransformMatrix(const FColorSpace & Src,const FColorSpace & Dst,EChromaticAdaptationMethod Method)
```

AST · строки 365–382

```
367 Если (Method == UE::Color::EChromaticAdaptationMethod::None)
369   Возвращает Src.GetRgbToXYZ() * Dst.GetXYZToRgb()
372 Объявляет — const FVector3d SrcWhite = Src.GetRgbToXYZ().TransformVector(FVector3d::One());
373 Объявляет — const FVector3d DstWhite = Dst.GetRgbToXYZ().TransformVector(FVector3d::One());
375 Если (SrcWhite.Equals(DstWhite, 1.e-7))
377   Возвращает Src.GetRgbToXYZ() * Dst.GetXYZToRgb()
380 Объявляет — FMatrix44d ChromaticAdaptationMat = FColorSpaceTransform::CalcChromaticAdaptionMatrix(SrcWhite, DstWhite, Method);
381 Возвращает Src.GetRgbToXYZ() * ChromaticAdaptationMat * Dst.GetXYZToRgb()
```

<a id="sym-1188759"></a>

## UE::Color::FColorSpaceTransform::FColorSpaceTransform

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 384 · function

```
UE::Color::FColorSpaceTransform::FColorSpaceTransform(const FColorSpace & Src,const FColorSpace & Dst,EChromaticAdaptationMethod Method)
```

AST · строки 384–388

```
385 Инициализирует — : FMatrix44d(CalcColorSpaceTransformMatrix(Src,Dst,Method))
386 Пустое тело функции.
```

<a id="sym-1188760"></a>

## UE::Color::FColorSpaceTransform::FColorSpaceTransform

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 390 · function

```
UE::Color::FColorSpaceTransform::FColorSpaceTransform(FMatrix44d Matrix)
```

AST · строки 390–392

```
391 Инициализирует — : FMatrix44d(MoveTemp(Matrix))
392 Пустое тело функции.
```

<a id="sym-1188761"></a>

## UE::Color::FColorSpaceTransform::Apply

Source/Runtime/Core/Private/ColorManagement/ColorSpace.cpp, строка 394 · function

```
FLinearColor UE::Color::FColorSpaceTransform::Apply(const FLinearColor & Color) const
```

AST · строки 394–401

```
396 Объявляет — FLinearColor Result;
397 Объявляет — VectorRegister4Float VecP = VectorLoad(&Color.R);
398 Объявляет — VectorRegister4Float VecR = VectorTransformVector(VecP, this);
399 Вызывает VectorStore(VecR, &Result.R)
400 Возвращает Result
```

<a id="sym-1188762"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnrealColorManagementTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1188763"></a>

## TestMatricesDoubleEqual

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 46 · function

```
bool TestMatricesDoubleEqual(FMatrix44d & Mat0,FMatrix44d & Mat1,double Tolerance=0.0)
```

AST · строки 46–61

```
48 Цикл — for (int32 Row = 0; Row < 4; ++Row)
50   Цикл — for (int32 Column = 0; Column < 4; ++Column)
52     Объявляет — double Diff = Mat0.M[Row][Column] - Mat1.M[Row][Column];
53     Если (FMath::Abs(Diff) > Tolerance)
55       Вызывает UE_LOGF(LogUnrealColorManagementTest, Log, "Bad(%.8f) at [%i, %i]", Diff, Row, Column)
56       Возвращает false
60 Возвращает true
```

<a id="sym-1188764"></a>

## TestRgbToXyzConversionMatrices

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 63 · function

```
void TestRgbToXyzConversionMatrices()
```

AST · строки 63–124

```
67 Объявляет — using namespace UE::Color;
69 Объявляет — double Tolerance = 0.000001;
71 Объявляет — FMatrix44d Mat0 = FColorSpace(EColorSpace::sRGB).GetRgbToXYZ();
72 Объявляет — FMatrix44d Mat1 = FMatrix44d( {0.412390799266, 0.357584339384, 0.180480788402, 0.0}, {0.212639005872, 0.715168678768, 0.0721923153607, 0.0}, {0.0193308187156, 0.119194779795, 0.95053215225, 0.0}, {0,0,0,1} ).GetTransposed();
78 Вызывает CHECK_MESSAGE(TEXT("Rec709 RGB2XYZ Matrix Equality"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
80 Записывает в Mat0 значение FColorSpace(EColorSpace::Rec2020).GetRgbToXYZ()
81 Записывает в Mat1 значение FMatrix44d( {0.636958048301, 0.144616903586, 0.168880975164, 0.0}, {0.262700212011, 0.677998071519, 0.0593017164699, 0.0}, {4.99410657447e-17, 0.0280726930491, 1.06098505771, 0.0}, {0,0,0,1} ).GetTransposed()
87 Вызывает CHECK_MESSAGE(TEXT("Rec2020 RGB2XYZ Matrix Equality"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
89 Записывает в Mat0 значение FColorSpace(EColorSpace::ACESAP0).GetRgbToXYZ()
90 Записывает в Mat1 значение FMatrix44d( { 0.9525523959, 0.0, 9.36786e-05, 0.0 }, { 0.3439664498, 0.7281660966, -0.0721325464, 0.0 }, { 0.0, 0.0, 1.0088251844, 0.0 }, { 0,0,0,1 } ).GetTransposed()
96 Вызывает CHECK_MESSAGE(TEXT("AP0 RGB2XYZ Matrix Equality"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
98 Записывает в Mat0 значение FColorSpace(EColorSpace::ACESAP1).GetRgbToXYZ()
99 Записывает в Mat1 значение FMatrix44d( { 0.662454181109, 0.134004206456, 0.156187687005, 0.0 }, { 0.272228716781, 0.674081765811, 0.0536895174079, 0.0 }, { -0.00557464949039, 0.00406073352898, 1.01033910031, 0.0 }, { 0,0,0,1 } ).GetTransposed()
105 Вызывает CHECK_MESSAGE(TEXT("AP1 RGB2XYZ Matrix Equality"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
107 Записывает в Mat0 значение FColorSpace(EColorSpace::P3DCI).GetRgbToXYZ()
108 Записывает в Mat1 значение FMatrix44d( {0.445169815565, 0.277134409207, 0.172282669816, 0.0}, {0.209491677913, 0.721595254161, 0.0689130679262, 0.0}, {-3.63410131697e-17, 0.047060560054, 0.907355394362, 0.0}, {0,0,0,1} ).GetTransposed()
114 Вызывает CHECK_MESSAGE(TEXT("P3DCI RGB2XYZ Matrix Equality"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
116 Записывает в Mat0 значение FColorSpace(EColorSpace::P3D65).GetRgbToXYZ()
117 Записывает в Mat1 значение FMatrix44d( {0.486570948648, 0.265667693169, 0.198217285234, 0.0}, {0.22897456407, 0.691738521837, 0.0792869140937, 0.0}, {-3.97207551693e-17, 0.0451133818589, 1.0439443689, 0.0}, {0,0,0,1} ).GetTransposed()
123 Вызывает CHECK_MESSAGE(TEXT("P3D65 RGB2XYZ Matrix Equality"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
```

<a id="sym-1188765"></a>

## TestColorSpaceTransforms

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 127 · function

```
void TestColorSpaceTransforms(UE::Color::EChromaticAdaptationMethod Method)
```

AST · строки 127–240

```
131 Объявляет — using namespace UE::Color;
133 Объявляет — double Tolerance = UE_SMALL_NUMBER;
135 Объявляет — const FColorSpace Src = FColorSpace(EColorSpace::ACESAP1);
136 Объявляет — FMatrix44d Mat0, Mat1;
138 Если (Method == UE::Color::EChromaticAdaptationMethod::None)
140   Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::sRGB), Method)
141   Записывает в Mat1 значение FMatrix44d( { 1.73125381945, -0.604043087283, -0.0801077089571, 0.0 }, { -0.131618928589, 1.13484150569, -0.00867943255179, 0.0 }, { -0.0245682525938, -0.125750404281, 1.06563695775, 0.0 }, {0,0,0,1} ).GetTransposed()
147   Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 without chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
149   Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::Rec2020), Method)
150   Записывает в Mat1 значение FMatrix44d( { 1.04179138412, -0.0107415627227, -0.00696187506631, 0.0 }, { -0.00168312771738, 1.00036605073, -0.0014082109903, 0.0 }, { -0.005209686529, -0.0226414456785, 0.95230241486, 0.0 }, { 0,0,0,1 } ).GetTransposed()
156   Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 without chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
158   Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::ACESAP0), Method)
159   Записывает в Mat1 значение FMatrix44d( { 0.695452241359, 0.140678696471, 0.163869062214, 0.0 }, { 0.0447945633525, 0.859671118443, 0.0955343182103, 0.0 }, { -0.00552588255811, 0.00402521030598, 1.00150067225, 0.0 }, { 0,0,0,1 } ).GetTransposed()
165   Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 without chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
167   Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::ACESAP1), Method)
168   Записывает в Mat1 значение FMatrix44d::Identity
169   Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 without chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
171   Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::P3DCI), Method)
172   Записывает в Mat1 значение FMatrix44d( { 1.53077277413, -0.322790385146, -0.0736971869439, 0.0 }, { -0.0668950445367, 1.03255367118, -0.0105932139741, 0.0 }, { -0.0026742897488, -0.0490786970568, 1.11404817691, 0.0 }, { 0,0,0,1 } ).GetTransposed()
178   Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 without chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
180   Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::P3D65), Method)
181   Записывает в Mat1 значение FMatrix44d( { 1.40052305923, -0.295324940013, -0.067426473386, 0.0 }, { -0.069782360156, 1.07712062473, -0.0110504369624, 0.0 }, { -0.0023243874884, -0.0426572735573, 0.968286867584, 0.0 }, { 0,0,0,1 } ).GetTransposed()
187   Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 without chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
189 Иначе
189   Если (Method == UE::Color::EChromaticAdaptationMethod::Bradford)
191     Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::sRGB), Method)
192     Записывает в Mat1 значение FMatrix44d( { 1.70505099266, -0.621792120657, -0.083258872001, 0.0 }, { -0.130256417507, 1.14080473658, -0.0105483190684, 0.0 }, { -0.0240033568046, -0.128968976065, 1.15297233287, 0.0 }, { 0,0,0,1 } ).GetTransposed()
198     Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 with Bradford chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
200     Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::Rec2020), Method)
201     Записывает в Mat1 значение FMatrix44d( { 1.02582474767, -0.0200531908382, -0.0057715568278, 0.0 }, { -0.00223436951998, 1.00458650189, -0.0023521323685, 0.0 }, { -0.00501335146809, -0.0252900718108, 1.03030342328, 0.0 }, { 0,0,0,1 } ).GetTransposed()
207     Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 with Bradford chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
209     Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::ACESAP0), Method)
210     Записывает в Mat1 значение FMatrix44d( { 0.695452241359, 0.140678696471, 0.163869062214, 0.0 }, { 0.0447945633525, 0.859671118443, 0.0955343182103, 0.0 }, { -0.00552588255811, 0.00402521030598, 1.00150067225, 0.0 }, { 0,0,0,1 } ).GetTransposed()
216     Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 with Bradford chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
218     Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::ACESAP1), Method)
219     Записывает в Mat1 значение FMatrix44d::Identity
220     Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 with Bradford chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
222     Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::P3DCI), Method)
223     Записывает в Mat1 значение FMatrix44d( { 1.46412016696, -0.393327041647, -0.0707931253151, 0.0 }, { -0.0664765138416, 1.07529152526, -0.00881501141699, 0.0 }, { -0.00255286167095, -0.0470296027287, 1.0495824644, 0.0 }, { 0,0,0,1 } ).GetTransposed()
229     Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 with Bradford chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
231     Записывает в Mat0 значение FColorSpaceTransform(Src, FColorSpace(EColorSpace::P3D65), Method)
232     Записывает в Mat1 значение FMatrix44d( { 1.37921412825, -0.308864144674, -0.0703499835796, 0.0 }, { -0.0693348583814, 1.082296746, -0.012961887621, 0.0 }, { -0.00215900951357, -0.0454593248373, 1.04761833435, 0.0 }, { 0,0,0,1 } ).GetTransposed()
238     Вызывает CHECK_MESSAGE(TEXT("AP1->Rec709 with Bradford chromatic adaptation"), TestMatricesDoubleEqual(Mat0, Mat1, Tolerance))
```

<a id="sym-1188766"></a>

## TestAppliedColorTransforms

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 242 · function

```
void TestAppliedColorTransforms()
```

AST · строки 242–263

```
244 Объявляет — using namespace UE::Color;
250 Операция — struct FAlignmentTest { float Nudge = 0.0f; FLinearColor SrcColor = FLinearColor(1.0f, 0.5f, 0.0f); }
256 Объявляет — FColorSpaceTransform Transform = FColorSpaceTransform(FColorSpace(EColorSpace::sRGB), FColorSpace(EColorSpace::ACESAP1), EChromaticAdaptationMethod::Bradford);
258 Объявляет — TUniquePtr<FAlignmentTest> AlignmentTest = MakeUnique<FAlignmentTest>();
259 Объявляет — FLinearColor ExpectedResult = FLinearColor(0.78285898f, 0.52837066f, 0.07540048f);
260 Объявляет — FLinearColor Result = Transform.Apply(AlignmentTest->SrcColor);
262 Вызывает CHECK_MESSAGE(TEXT("FLinearColor sRGB->AP1 color transform"), Result.Equals(ExpectedResult, UE_SMALL_NUMBER))
```

<a id="sym-1188767"></a>

## TestLuminance

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 265 · function

```
void TestLuminance()
```

AST · строки 265–279

```
267 Объявляет — using namespace UE::Color;
271 Объявляет — FLinearColor LuminanceFactors = FColorSpace(EColorSpace::sRGB).GetLuminanceFactors();
272 Вызывает CHECK_MESSAGE(TEXT("sRGB luminance factors equality test"), LuminanceFactors.Equals(FLinearColor(0.212639005872f, 0.715168678768f, 0.0721923153607f), UE_SMALL_NUMBER))
274 Записывает в LuminanceFactors значение FColorSpace(EColorSpace::ACESAP1).GetLuminanceFactors()
275 Вызывает CHECK_MESSAGE(TEXT("ACESAP1 luminance factors equality test"), LuminanceFactors.Equals(FLinearColor(0.272228716781f, 0.674081765811f, 0.0536895174079f), UE_SMALL_NUMBER))
277 Записывает в LuminanceFactors значение FColorSpace(EColorSpace::Rec2020).GetLuminanceFactors()
278 Вызывает CHECK_MESSAGE(TEXT("Rec2020 luminance factors equality test"), LuminanceFactors.Equals(FLinearColor(0.262700212011f, 0.677998071519f, 0.0593017164699f), UE_SMALL_NUMBER))
```

<a id="sym-1188768"></a>

## TestRgbToXyzConversionMatrices

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 434 · prototype

```
TestRgbToXyzConversionMatrices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1188769"></a>

## TestColorSpaceTransforms

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 437 · prototype

```
TestColorSpaceTransforms(EChromaticAdaptationMethod::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188770"></a>

## TestColorSpaceTransforms

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 440 · prototype

```
TestColorSpaceTransforms(EChromaticAdaptationMethod::Bradford)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188771"></a>

## TestAppliedColorTransforms

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 443 · prototype

```
TestAppliedColorTransforms()
```

Реализация для этой записи пока не установлена.

<a id="sym-1188772"></a>

## TestLuminance

Source/Runtime/Core/Private/ColorManagement/Tests/ColorManagementTests.cpp, строка 446 · prototype

```
TestLuminance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1188773"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTransferFunctions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1188774"></a>

## UE::Color::GetTransferFunction

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 11 · function

```
TFunction<float (float)> UE::Color::GetTransferFunction(EEncoding SourceEncoding,bool bIsEncode)
```

AST · строки 11–41

```
13 Выбор ветви — switch (SourceEncoding)
15   Ветка EEncoding::None
15     Возвращает &Linear
16   Ветка EEncoding::Linear
16     Возвращает &Linear
17   Ветка EEncoding::sRGB
17     Возвращает bIsEncode ? &EncodeSRGB : &DecodeSRGB
18   Ветка EEncoding::ST2084
18     Возвращает bIsEncode ? &EncodeST2084 : &DecodeST2084
19   Ветка EEncoding::Gamma22
19     Возвращает bIsEncode ? &EncodeGamma22 : &DecodeGamma22
20   Ветка EEncoding::BT1886
20     Возвращает bIsEncode ? &EncodeBT1886 : &DecodeBT1886
21   Ветка EEncoding::Gamma26
21     Возвращает bIsEncode ? &EncodeGamma26 : &DecodeGamma26
22   Ветка EEncoding::Cineon
22     Возвращает bIsEncode ? &EncodeCineon : &DecodeCineon
23   Ветка EEncoding::REDLog
23     Возвращает bIsEncode ? &EncodeREDLog : &DecodeREDLog
24   Ветка EEncoding::REDLog3G10
24     Возвращает bIsEncode ? &EncodeREDLog3G10 : &DecodeREDLog3G10
25   Ветка EEncoding::SLog1
25     Возвращает bIsEncode ? &EncodeSLog1 : &DecodeSLog1
26   Ветка EEncoding::SLog2
26     Возвращает bIsEncode ? &EncodeSLog2 : &DecodeSLog2
27   Ветка EEncoding::SLog3
27     Возвращает bIsEncode ? &EncodeSLog3 : &DecodeSLog3
28   Ветка EEncoding::AlexaV3LogC
28     Возвращает bIsEncode ? &EncodeArriAlexaV3LogC : &DecodeArriAlexaV3LogC
29   Ветка EEncoding::CanonLog
29     Возвращает bIsEncode ? &EncodeCanonLog : &DecodeCanonLog
30   Ветка EEncoding::ProTune
30     Возвращает bIsEncode ? &EncodeGoProProTune : &DecodeGoProProTune
31   Ветка EEncoding::VLog
31     Возвращает bIsEncode ? &EncodePanasonicVLog : &DecodePanasonicVLog
32   Ветка EEncoding::HLG
32     Возвращает bIsEncode ? &EncodeHLG : &DecodeHLG
33   Ветка default
34     Вызывает check(false)
35     Выходит из ближайшего цикла или switch — break;
38 Вызывает UE_LOGF(LogTransferFunctions, Warning, "Failed to find valid transfer function for enum value %d.", int(SourceEncoding))
40 Возвращает nullptr
```

<a id="sym-1188775"></a>

## UE::Color::__anon546833740111::HLG_SystemGamma

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 46 · function

```
float UE::Color::__anon546833740111::HLG_SystemGamma(const float PeakLuminance)
```

AST · строки 46–49

```
48 Возвращает 1.2f + 0.42f * FMath::LogX(10.0f, PeakLuminance / 1000.0f)
```

<a id="sym-1188776"></a>

## UE::Color::__anon546833740111::HLG_SystemGamma_Extended

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 51 · function

```
float UE::Color::__anon546833740111::HLG_SystemGamma_Extended(const float PeakLuminance)
```

AST · строки 51–58

```
54 Объявляет — constexpr float Kappa = 1.111f;
55 Объявляет — const float Exponent = FMath::Log2(PeakLuminance / 1000.0f);
57 Возвращает 1.2f * FMath::Pow(Kappa, Exponent)
```

<a id="sym-1188777"></a>

## UE::Color::__anon546833740111::HLG_OOTF

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 60 · function

```
FLinearColor UE::Color::__anon546833740111::HLG_OOTF(const FLinearColor & Value,const float PeakLuminance,const float Gamma)
```

AST · строки 60–72

```
62 Объявляет — const float Alpha = PeakLuminance;
63 Объявляет — const float Ys = FColorSpace::GetRec2020().GetLuminance(Value);
65 Если (Ys <= 0.0f)
67   Возвращает FLinearColor(0.0f, 0.0f, 0.0f, Value.A)
70 Объявляет — const float Scale = Alpha * FMath::Pow(Ys, Gamma - 1.0f);
71 Возвращает FLinearColor(Value.R * Scale, Value.G * Scale, Value.B * Scale, Value.A)
```

<a id="sym-1188778"></a>

## UE::Color::__anon546833740111::HLG_InverseOOTF

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 74 · function

```
FLinearColor UE::Color::__anon546833740111::HLG_InverseOOTF(const FLinearColor & Value,const float PeakLuminance,const float Gamma)
```

AST · строки 74–86

```
76 Объявляет — const float Alpha = PeakLuminance;
77 Объявляет — const float Yd = FColorSpace::GetRec2020().GetLuminance(Value);
79 Если (Yd <= 0.0f)
81   Возвращает FLinearColor(0.0f, 0.0f, 0.0f, Value.A)
84 Объявляет — const float Scale = FMath::Pow(Yd / Alpha, (1.0f - Gamma) / Gamma) / Alpha;
85 Возвращает FLinearColor(Value.R * Scale, Value.G * Scale, Value.B * Scale, Value.A)
```

<a id="sym-1188779"></a>

## UE::Color::EncodeHLG_2100

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 90 · function

```
FLinearColor UE::Color::EncodeHLG_2100(const FLinearColor & LinearDisplayReferred,const float PeakLuminance,const float BlackLuminance)
```

AST · строки 90–132

```
92 Если (!ensureMsgf(PeakLuminance > 0.0f, TEXT("Peak luminance should be positive, aborting.")))
94   Возвращает LinearDisplayReferred
97 Если (!ensureMsgf(BlackLuminance >= 0.0f && BlackLuminance < PeakLuminance, TEXT("Black luminance is out of range, aborting.")))
99   Возвращает LinearDisplayReferred
102 Объявляет — const float Gamma = (PeakLuminance < 400.0f || PeakLuminance > 2000.0f) ? HLG_SystemGamma_Extended(PeakLuminance) : HLG_SystemGamma(PeakLuminance);
107 Объявляет — float Beta = FMath::Sqrt(3.0f * FMath::Pow(BlackLuminance / PeakLuminance, 1.0f / Gamma));
111 Если (!ensureMsgf(Beta < 1.0f, TEXT("HLG Beta (%.4f) >= 1 from BlackLuminance=%.2f, PeakLuminance=%.2f. Clamping." " Reduce BlackLuminance so that Lb/Lw < (1/3)^gamma."), Beta, BlackLuminance, PeakLuminance))
114   Записывает в Beta значение 1.0f - UE_SMALL_NUMBER
118 Объявляет — FLinearColor Output = HLG_InverseOOTF(LinearDisplayReferred, PeakLuminance, Gamma);
121 Записывает в Output.R значение EncodeHLG(Output.R)
122 Записывает в Output.G значение EncodeHLG(Output.G)
123 Записывает в Output.B значение EncodeHLG(Output.B)
126 Объявляет — const float InvBetaRange = 1.0f / (1.0f - Beta);
127 Записывает в Output.R значение (Output.R - Beta) * InvBetaRange
128 Записывает в Output.G значение (Output.G - Beta) * InvBetaRange
129 Записывает в Output.B значение (Output.B - Beta) * InvBetaRange
131 Возвращает Output
```

<a id="sym-1188780"></a>

## UE::Color::DecodeHLG_2100

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 134 · function

```
FLinearColor UE::Color::DecodeHLG_2100(const FLinearColor & EncodedSceneReferred,const float PeakLuminance,const float BlackLuminance)
```

AST · строки 134–176

```
136 Если (!ensureMsgf(PeakLuminance > 0.0f, TEXT("Peak luminance should be positive, aborting.")))
138   Возвращает EncodedSceneReferred
141 Если (!ensureMsgf(BlackLuminance >= 0.0f && BlackLuminance < PeakLuminance, TEXT("Black luminance is out of range, aborting.")))
143   Возвращает EncodedSceneReferred
146 Объявляет — const float Gamma = (PeakLuminance < 400.0f || PeakLuminance > 2000.0f) ? HLG_SystemGamma_Extended(PeakLuminance) : HLG_SystemGamma(PeakLuminance);
151 Объявляет — float Beta = FMath::Sqrt(3.0f * FMath::Pow(BlackLuminance / PeakLuminance, 1.0f / Gamma));
155 Если (!ensureMsgf(Beta < 1.0f, TEXT("HLG Beta (%.4f) >= 1 from BlackLuminance=%.2f, PeakLuminance=%.2f. Clamping." " Reduce BlackLuminance so that Lb/Lw < (1/3)^gamma."), Beta, BlackLuminance, PeakLuminance))
158   Записывает в Beta значение 1.0f - UE_SMALL_NUMBER
163 Объявляет — const float BetaRange = 1.0f - Beta;
164 Объявляет — FLinearColor Output = EncodedSceneReferred;
165 Записывает в Output.R значение FMath::Max(0.0f, BetaRange * Output.R + Beta)
166 Записывает в Output.G значение FMath::Max(0.0f, BetaRange * Output.G + Beta)
167 Записывает в Output.B значение FMath::Max(0.0f, BetaRange * Output.B + Beta)
170 Записывает в Output.R значение DecodeHLG(Output.R)
171 Записывает в Output.G значение DecodeHLG(Output.G)
172 Записывает в Output.B значение DecodeHLG(Output.B)
175 Возвращает HLG_OOTF(Output, PeakLuminance, Gamma)
```

<a id="sym-1188781"></a>

## UE::Color::GetEncodeFunction

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 178 · function

```
TFunction<float (float)> UE::Color::GetEncodeFunction(EEncoding SourceEncoding)
```

Возвращает результат GetTransferFunction с аргументами SourceEncoding, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает GetTransferFunction(SourceEncoding, true)
```

<a id="sym-1188782"></a>

## UE::Color::GetDecodeFunction

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 183 · function

```
TFunction<float (float)> UE::Color::GetDecodeFunction(EEncoding SourceEncoding)
```

Возвращает результат GetTransferFunction с аргументами SourceEncoding, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает GetTransferFunction(SourceEncoding, false)
```

<a id="sym-1188783"></a>

## UE::Color::Encode

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 188 · function

```
float UE::Color::Encode(EEncoding SourceEncoding,float Value)
```

AST · строки 188–198

```
190 Если (TFunction<float(float)> TransferFn = GetEncodeFunction(SourceEncoding))
192   Возвращает TransferFn(Value)
194 Иначе
196   Возвращает Value
```

<a id="sym-1188784"></a>

## UE::Color::Decode

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 200 · function

```
float UE::Color::Decode(EEncoding SourceEncoding,float Value)
```

AST · строки 200–210

```
202 Если (TFunction<float(float)> TransferFn = GetDecodeFunction(SourceEncoding))
204   Возвращает TransferFn(Value)
206 Иначе
208   Возвращает Value
```

<a id="sym-1188785"></a>

## UE::Color::GetColorEncodeFunction

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 212 · function

```
TFunction<FLinearColor (const FLinearColor &)> UE::Color::GetColorEncodeFunction(EEncoding SourceEncoding)
```

AST · строки 212–225

```
214 Объявляет — TFunction<float(float)> TransferFn = GetEncodeFunction(SourceEncoding);
216 Если (!TransferFn)
218   Возвращает nullptr
221 Возвращает [TransferFn](const FLinearColor& Color) -> FLinearColor { return FLinearColor(TransferFn(Color.R), TransferFn(Color.G), TransferFn(Color.B), Color.A); }
```

<a id="sym-1188786"></a>

## UE::Color::GetColorEncodeFunction::__anon546833740202

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 222 · function

```
FLinearColor UE::Color::GetColorEncodeFunction::__anon546833740202(const FLinearColor& Color)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [TransferFn]
223 Возвращает FLinearColor(TransferFn(Color.R), TransferFn(Color.G), TransferFn(Color.B), Color.A)
```

<a id="sym-1188787"></a>

## UE::Color::GetColorDecodeFunction

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 227 · function

```
TFunction<FLinearColor (const FLinearColor &)> UE::Color::GetColorDecodeFunction(EEncoding SourceEncoding)
```

AST · строки 227–240

```
229 Объявляет — TFunction<float(float)> TransferFn = GetDecodeFunction(SourceEncoding);
231 Если (!TransferFn)
233   Возвращает nullptr
236 Возвращает [TransferFn](const FLinearColor& Color) -> FLinearColor { return FLinearColor(TransferFn(Color.R), TransferFn(Color.G), TransferFn(Color.B), Color.A); }
```

<a id="sym-1188788"></a>

## UE::Color::GetColorDecodeFunction::__anon546833740302

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 237 · function

```
FLinearColor UE::Color::GetColorDecodeFunction::__anon546833740302(const FLinearColor& Color)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [TransferFn]
238 Возвращает FLinearColor(TransferFn(Color.R), TransferFn(Color.G), TransferFn(Color.B), Color.A)
```

<a id="sym-1188789"></a>

## UE::Color::Encode

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 242 · function

```
FLinearColor UE::Color::Encode(EEncoding SourceEncoding,const FLinearColor & Color)
```

AST · строки 242–252

```
244 Если (TFunction<FLinearColor(const FLinearColor&)> TransferFn = GetColorEncodeFunction(SourceEncoding))
246   Возвращает TransferFn(Color)
248 Иначе
250   Возвращает Color
```

<a id="sym-1188790"></a>

## UE::Color::Decode

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 254 · function

```
FLinearColor UE::Color::Decode(EEncoding SourceEncoding,const FLinearColor & Color)
```

AST · строки 254–264

```
256 Если (TFunction<FLinearColor(const FLinearColor&)> TransferFn = GetColorDecodeFunction(SourceEncoding))
258   Возвращает TransferFn(Color)
260 Иначе
262   Возвращает Color
```

<a id="sym-1188791"></a>

## UE::Color::GetReferenceWhiteLinearScale

Source/Runtime/Core/Private/ColorManagement/TransferFunctions.cpp, строка 266 · function

```
float UE::Color::GetReferenceWhiteLinearScale(EEncoding Encoding,EReferenceWhite ReferenceWhite,EReferenceWhiteDirection Direction)
```

AST · строки 266–329

```
268 Если (ReferenceWhite == EReferenceWhite::None)
270   Возвращает 1.0f
275 Объявляет — float EncodeScale = 1.0f;
276 Выбор ветви — switch (ReferenceWhite)
278   Ветка EReferenceWhite::BT2408
279     Выбор ветви — switch (Encoding)
281       Ветка EEncoding::ST2084
283         Записывает в EncodeScale значение 203.0f
284         Выходит из ближайшего цикла или switch — break;
285       Ветка EEncoding::HLG
292         Объявляет — static const float Scale = DecodeHLG(0.75f);
293         Записывает в EncodeScale значение Scale
294         Выходит из ближайшего цикла или switch — break;
296       Ветка default
297         Возвращает 1.0f
299     Выходит из ближайшего цикла или switch — break;
300   Ветка EReferenceWhite::BT1886
302     Выбор ветви — switch (Encoding)
304       Ветка EEncoding::ST2084
305         Записывает в EncodeScale значение 100.0f
306         Выходит из ближайшего цикла или switch — break;
307       Ветка EEncoding::HLG
314         Объявляет — static const float Scale = FMath::Pow(100.0f / 1000.0f, 1.0f / 1.2f);
315         Записывает в EncodeScale значение Scale
316         Выходит из ближайшего цикла или switch — break;
318       Ветка default
319         Возвращает 1.0f
321     Выходит из ближайшего цикла или switch — break;
322   Ветка EReferenceWhite::DisableNormalization
323     Возвращает 1.0f
324   Ветка default
325     Возвращает 1.0f
328 Возвращает (Direction == EReferenceWhiteDirection::Decode) ? (1.0f / EncodeScale) : EncodeScale
```

<a id="sym-1188792"></a>

## UE::CompressedBuffer::Private::FHeader::IsValid

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 76 · prototype

```
bool UE::CompressedBuffer::Private::FHeader::IsValid(const FCompositeBuffer & CompressedData)
```

[Разбор связанной реализации](symbols-1189.md#sym-1188853)

Комментарий исходника

```
Checks validity of the buffer based on the magic number, method, and CRC-32.
```

<a id="sym-1188793"></a>

## UE::CompressedBuffer::Private::FHeader::IsValid

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 77 · function

```
bool UE::CompressedBuffer::Private::FHeader::IsValid(const FSharedBuffer & CompressedData)
```

AST · строки 77–77

```
77 Возвращает IsValid(FCompositeBuffer(CompressedData))
```

<a id="sym-1188794"></a>

## UE::CompressedBuffer::Private::FHeader::Read

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 80 · function

```
FHeader UE::CompressedBuffer::Private::FHeader::Read(const FCompositeBuffer & CompressedData)
```

AST · строки 80–89

```
82 Объявляет — FHeader Header;
83 Если (sizeof(FHeader) <= CompressedData.GetSize())
85   Вызывает CompressedData.CopyTo(MakeMemoryView(&Header, &Header + 1))
86   Вызывает Header.ByteSwap()
88 Возвращает Header
```

<a id="sym-1188795"></a>

## UE::CompressedBuffer::Private::FHeader::Write

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 96 · function

```
void UE::CompressedBuffer::Private::FHeader::Write(const FMutableMemoryView HeaderView) const
```

AST · строки 96–105

```
98 Объявляет — FHeader Header = *this;
99 Вызывает Header.ByteSwap()
100 Вызывает HeaderView.CopyFrom(MakeMemoryView(&Header, &Header + 1))
101 Вызывает Header.ByteSwap()
102 Записывает в Header.Crc32 значение CalculateCrc32(HeaderView)
103 Вызывает Header.ByteSwap()
104 Вызывает HeaderView.CopyFrom(MakeMemoryView(&Header, &Header + 1))
```

<a id="sym-1188796"></a>

## UE::CompressedBuffer::Private::FHeader::CalculateCrc32

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 108 · function

```
uint32 UE::CompressedBuffer::Private::FHeader::CalculateCrc32(const FMemoryView HeaderView)
```

AST с фрагментами · строки 108–119

```
110 Объявляет — uint32 Crc32 = 0;
111 Объявляет — constexpr uint64 MethodOffset = STRUCT_OFFSET(FHeader, Method);
112 Фрагмент с неоднозначным синтаксисом — for (FMemoryView View = HeaderView + MethodOffset; const uint64 ViewSize = View.GetSize();) { const int32 Size = int32(FMath::Min<uint64>(ViewSize, MAX_int32)); Crc32 = FCrc::MemCrc32(View.GetData(), Size, Crc32); View += Size; } return Crc32;
```

<a id="sym-1188797"></a>

## UE::CompressedBuffer::Private::FHeader::ByteSwap

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 121 · function

```
void UE::CompressedBuffer::Private::FHeader::ByteSwap()
```

AST · строки 121–128

```
123 Записывает в Magic значение NETWORK_ORDER32(Magic)
124 Записывает в Crc32 значение NETWORK_ORDER32(Crc32)
125 Записывает в BlockCount значение NETWORK_ORDER32(BlockCount)
126 Записывает в TotalRawSize значение NETWORK_ORDER64(TotalRawSize)
127 Записывает в TotalCompressedSize значение NETWORK_ORDER64(TotalCompressedSize)
```

<a id="sym-1188798"></a>

## UE::CompressedBuffer::Private::FHeader::TryGetCompressParameters

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 130 · function

```
bool UE::CompressedBuffer::Private::FHeader::TryGetCompressParameters(ECompressedBufferCompressor & OutCompressor,ECompressedBufferCompressionLevel & OutCompressionLevel,uint64 & OutBlockSize) const
```

AST · строки 130–150

```
135 Выбор ветви — switch (Method)
137   Ветка EMethod::None
138     Записывает в OutCompressor значение ECompressedBufferCompressor::NotSet
139     Записывает в OutCompressionLevel значение ECompressedBufferCompressionLevel::None
140     Записывает в OutBlockSize значение 0
141     Возвращает true
142   Ветка EMethod::Oodle
143     Записывает в OutCompressor значение ECompressedBufferCompressor(Compressor)
144     Записывает в OutCompressionLevel значение ECompressedBufferCompressionLevel(CompressionLevel)
145     Записывает в OutBlockSize значение uint64(1) << BlockSizeExponent
146     Возвращает true
147   Ветка default
148     Возвращает false
```

<a id="sym-1188799"></a>

## UE::CompressedBuffer::Private::FDecoderSource::SupportsParallelRead

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 160 · prototype

```
bool UE::CompressedBuffer::Private::FDecoderSource::SupportsParallelRead() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188800"></a>

## UE::CompressedBuffer::Private::FDecoderSource::Read

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 161 · prototype

```
bool UE::CompressedBuffer::Private::FDecoderSource::Read(uint64 Offset,FMutableMemoryView Data) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188801"></a>

## UE::CompressedBuffer::Private::FDecoderSource::ReadOrView

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 162 · prototype

```
FMemoryView UE::CompressedBuffer::Private::FDecoderSource::ReadOrView(uint64 Offset,uint64 Size,FDecoderContext & Context) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188802"></a>

## UE::CompressedBuffer::Private::FDecoderSource::ReadToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 163 · prototype

```
FCompositeBuffer UE::CompressedBuffer::Private::FDecoderSource::ReadToComposite(uint64 Offset,uint64 Size) const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188803"></a>

## UE::CompressedBuffer::Private::FEncoder::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 169 · prototype

```
FCompositeBuffer UE::CompressedBuffer::Private::FEncoder::Compress(const FCompositeBuffer & RawData,uint64 BlockSize) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188804"></a>

## UE::CompressedBuffer::Private::FDecoder::GetHeaderSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 175 · prototype

```
uint64 UE::CompressedBuffer::Private::FDecoder::GetHeaderSize(const FHeader & Header) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188805"></a>

## UE::CompressedBuffer::Private::FDecoder::TryDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 176 · prototype

```
bool UE::CompressedBuffer::Private::FDecoder::TryDecompressTo(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,FMemoryView HeaderView,uint64 RawOffset,FMutableMemoryView RawView,ECompressedBufferDecompressFlags Flags) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188806"></a>

## UE::CompressedBuffer::Private::FDecoder::DecompressToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 177 · prototype

```
FCompositeBuffer UE::CompressedBuffer::Private::FDecoder::DecompressToComposite(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,uint64 RawOffset,uint64 RawSize) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188807"></a>

## UE::CompressedBuffer::Private::FNoneEncoder::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 185 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::FNoneEncoder::Compress(const FCompositeBuffer & RawData,const uint64 BlockSize) const
```

AST · строки 185–197

```
187 Объявляет — FHeader Header;
188 Записывает в Header.Method значение EMethod::None
189 Записывает в Header.BlockCount значение 1
190 Записывает в Header.TotalRawSize значение RawData.GetSize()
191 Записывает в Header.TotalCompressedSize значение Header.TotalRawSize + sizeof(FHeader)
192 Записывает в Header.RawHash значение FBlake3::HashBuffer(RawData)
194 Объявляет — FUniqueBuffer HeaderData = FUniqueBuffer::Alloc(sizeof(FHeader));
195 Вызывает Header.Write(HeaderData)
196 Возвращает FCompositeBuffer(HeaderData.MoveToShared(), RawData.MakeOwned())
```

<a id="sym-1188808"></a>

## UE::CompressedBuffer::Private::FNoneDecoder::GetHeaderSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 203 · function

```
uint64 UE::CompressedBuffer::Private::FNoneDecoder::GetHeaderSize(const FHeader & Header) const
```

Возвращает результат sizeof с аргументами FHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает sizeof(FHeader)
```

<a id="sym-1188809"></a>

## UE::CompressedBuffer::Private::FNoneDecoder::TryDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 208 · function

```
bool UE::CompressedBuffer::Private::FNoneDecoder::TryDecompressTo(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,const uint64 RawOffset,const FMutableMemoryView RawView,const ECompressedBufferDecompressFlags Flags) const
```

AST · строки 208–225

```
217 Если (Header.Method == EMethod::None && RawOffset <= Header.TotalRawSize && RawView.GetSize() <= Header.TotalRawSize - RawOffset && Header.TotalCompressedSize == Header.TotalRawSize + sizeof(FHeader))
222   Возвращает Source.Read(sizeof(FHeader) + RawOffset, RawView)
224 Возвращает false
```

<a id="sym-1188810"></a>

## UE::CompressedBuffer::Private::FNoneDecoder::DecompressToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 227 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::FNoneDecoder::DecompressToComposite(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,const uint64 RawOffset,const uint64 RawSize) const
```

AST · строки 227–243

```
235 Если (Header.Method == EMethod::None && RawOffset <= Header.TotalRawSize && RawSize <= Header.TotalRawSize - RawOffset && Header.TotalCompressedSize == Header.TotalRawSize + sizeof(FHeader))
240   Возвращает Source.ReadToComposite(sizeof(FHeader) + RawOffset, RawSize)
242 Возвращает FCompositeBuffer()
```

<a id="sym-1188811"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 251 · prototype

```
FCompositeBuffer UE::CompressedBuffer::Private::FBlockEncoder::Compress(const FCompositeBuffer & RawData,uint64 BlockSize) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188818)

<a id="sym-1188812"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::GetMethod

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 254 · prototype

```
EMethod UE::CompressedBuffer::Private::FBlockEncoder::GetMethod() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188813"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::GetCompressor

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 255 · prototype

```
uint8 UE::CompressedBuffer::Private::FBlockEncoder::GetCompressor() const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188814"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::GetCompressionLevel

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 256 · prototype

```
uint8 UE::CompressedBuffer::Private::FBlockEncoder::GetCompressionLevel() const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188815"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::CompressBlockBound

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 257 · prototype

```
uint64 UE::CompressedBuffer::Private::FBlockEncoder::CompressBlockBound(uint64 RawSize) const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188816"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::CompressBlock

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 258 · prototype

```
bool UE::CompressedBuffer::Private::FBlockEncoder::CompressBlock(FMutableMemoryView & CompressedData,FMemoryView RawData) const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188817"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::GetCompressedBlocksBound

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 261 · function

```
uint64 UE::CompressedBuffer::Private::FBlockEncoder::GetCompressedBlocksBound(const uint64 BlockCount,const uint64 BlockSize,const uint64 RawSize) const
```

AST · строки 261–269

```
263 Выбор ветви — switch (BlockCount)
265   Ветка 0
265     Возвращает 0
266   Ветка 1
266     Возвращает CompressBlockBound(RawSize)
267   Ветка default
267     Возвращает CompressBlockBound(BlockSize) - BlockSize + RawSize
```

<a id="sym-1188818"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 272 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::FBlockEncoder::Compress(const FCompositeBuffer & RawData,const uint64 BlockSize) const
```

AST с фрагментами · строки 272–424

```
274 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlockEncoder.Compress)
276 Вызывает checkf(FMath::IsPowerOfTwo(BlockSize) && BlockSize <= MAX_uint32, TEXT("BlockSize must be a 32-bit power of two but was %" UINT64_FMT "."), BlockSize)
279 Объявляет — const uint64 RawSize = RawData.GetSize();
280 Если (RawSize == 0)
282   Возвращает FCompositeBuffer()
285 Объявляет — const int64 BlockCount = FMath::DivideAndRoundUp(RawSize, BlockSize);
286 Вызывает check(BlockCount > 0)
287 Вызывает checkf(BlockCount <= MAX_int32, TEXT("Raw data of size %" UINT64_FMT " with block size %" UINT64_FMT " requires " "%" UINT64_FMT " blocks, but the limit is %d."), RawSize, BlockSize, BlockCount, MAX_int32)
290 Объявляет — FBlake3 RawHash;
291 Объявляет — const uint64 MetaSize = sizeof(uint32) * BlockCount;
294 Объявляет — uint64 CompressedSize = 0;
295 Объявляет — FUniqueBuffer CompressedData;
296 Объявляет — TArray64<uint32> CompressedBlockSizes;
297 Объявляет — TArray<FSharedBuffer> CompressedBlocks;
299 Операция — struct FBlockContext { FUniqueBuffer RawBlockCopy; FMutableMemoryView CompressedBlocksView; }
306 Вызывает CompressedBlockSizes.SetNum(BlockCount)
307 Объявляет — TArray<FBlockContext> BlockContexts;
308 Вызывает ParallelForWithPreWorkWithTaskContext(TEXT("BlockEncoder.Compress.PF"), BlockContexts, int32(BlockCount), 1, // Executed on the calling thread to allocate the header and optionally the contiguous compressed blocks. [this, MetaSize, BlockCount, BlockSize, RawSize, &CompressedData, &CompressedBlocks](const int32 ContextIndex, const int32 ContextCount) -> FBlockContext { if (ContextCount == 1) { // Allocate a contiguous buffer for the header, metadata, and compressed blocks. const uint64 CompressedDataSize = sizeof(FHeader) + MetaSize + GetCompressedBlocksBound(BlockCount, BlockSize, RawSize); CompressedData = FUniqueBuffer::Alloc(CompressedDataSize); return {{}, CompressedData.GetView() + sizeof(FHeader) + MetaSize}; } if (ContextIndex == 0) { // Allocate a buffer for the header and metadata. The compressed blocks are allocated by workers. CompressedData = FUniqueBuffer::Alloc(sizeof(FHeader) + MetaSize); // Allocate space to store the non-contiguous compressed blocks from the workers. CompressedBlocks.SetNum(int32(BlockCount)); } return {}; }, // Executed in parallel to encode blocks. Blocks are contiguous when there is only one thread. [this, &RawHash, &RawData, RawSize, BlockSize, &CompressedBlocks, &CompressedBlockSizes](FBlockContext& BlockContext, const int32 BlockIndex) { const uint64 RawOffset = BlockIndex * BlockSize; const uint64 RawBlockSize = FMath::Min(RawSize - RawOffset, BlockSize); const FMemoryView RawBlock = RawData.ViewOrCopyRange(RawOffset, RawBlockSize, BlockContext.RawBlockCopy); FUniqueBuffer CompressedBlock; FMutableMemoryView CompressedBlockView = BlockContext.CompressedBlocksView; if (CompressedBlockView.IsEmpty()) { // Allocate compressed blocks on worker threads when there is more than one thread. CompressedBlock = FUniqueBuffer::Alloc(CompressBlockBound(RawBlockSize)); CompressedBlockView = CompressedBlock; } else { // Interleave hashing with encoding when there is only one thread. RawHash.Update(RawBlock); } if (!CompressBlock(CompressedBlockView, RawBlock)) { return; } uint64 CompressedBlockSize = CompressedBlockView.GetSize(); if (RawBlockSize <= CompressedBlockSize) { // Encoding did not compress the block. Copy the raw block. CompressedBlockSize = RawBlockSize; CompressedBlockView.CopyFrom(RawBlock); CompressedBlockView.LeftInline(CompressedBlockSize); } if (CompressedBlock.IsNull()) { // Blocks are contiguous. Update the view to the start of the next block. BlockContext.CompressedBlocksView += CompressedBlockSize; } else { // Blocks are non-contiguous. Store the view of this block to gather into a composite buffer. CompressedBlocks[BlockIndex] = FSharedBuffer::MakeView(CompressedBlockView, CompressedBlock.MoveToShared()); } // Record the compressed block size. A size of 0 is an error and is handled by CompressBlock. check(CompressedBlockSize > 0); CompressedBlockSizes[BlockIndex] = uint32(CompressedBlockSize); }, // Executed on the calling thread before it joins in with encoding blocks. [&RawHash, &RawData, &BlockContexts] { if (BlockContexts.Num() > 1) { // Hash the raw data in parallel with encoding the blocks when there are multiple threads. // @todo : on many-core systems like ThreadRippers this is the bottleneck (slower than compression) // use FXxHash64::HashBufferChunked instead. TRACE_CPUPROFILER_EVENT_SCOPE(FBlockEncoder.RawHash); RawHash.Update(RawData); } })
392 Перебор — for (const uint64 CompressedBlockSize : CompressedBlockSizes)
394   Если (CompressedBlockSize == 0)
396     Возвращает FCompositeBuffer()
398   Обновляет CompressedSize операцией += с CompressedBlockSize
402 Если (RawSize <= MetaSize + CompressedSize)
404   Возвращает FCompositeBuffer()
408 Вызывает Algo::ForEach(CompressedBlockSizes, [](uint32& Size) { Size = NETWORK_ORDER32(Size); })
409 Вызывает CompressedData.GetView().Mid(sizeof(FHeader), MetaSize).CopyFrom(MakeMemoryView(CompressedBlockSizes))
411 Объявляет — FHeader Header;
412 Записывает в Header.Method значение GetMethod()
413 Записывает в Header.Compressor значение GetCompressor()
414 Записывает в Header.CompressionLevel значение GetCompressionLevel()
415 Записывает в Header.BlockSizeExponent значение uint8(FMath::FloorLog2_64(BlockSize))
416 Записывает в Header.BlockCount значение IntCastChecked<uint32>(BlockCount)
417 Записывает в Header.TotalRawSize значение RawSize
418 Записывает в Header.TotalCompressedSize значение sizeof(FHeader) + MetaSize + CompressedSize
419 Записывает в Header.RawHash значение RawHash.Finalize()
420 Вызывает Header.Write(CompressedData.GetView().Left(sizeof(FHeader) + MetaSize))
422 Объявляет — const FMemoryView CompositeView = CompressedData.GetView().Left(Header.TotalCompressedSize);
423 Возвращает FCompositeBuffer(FSharedBuffer::MakeView(CompositeView, CompressedData.MoveToShared()), MoveTemp(CompressedBlocks))
```

<a id="sym-1188819"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0102

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 311 · function

```
FBlockContext UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0102(const int32 ContextIndex, const int32 ContextCount)
```

Лямбда AST · строки 311–327

```
310 Захват лямбды — [this, MetaSize, BlockCount, BlockSize, RawSize, &CompressedData, &CompressedBlocks]
312 Если (ContextCount == 1)
315   Объявляет — const uint64 CompressedDataSize = sizeof(FHeader) + MetaSize + GetCompressedBlocksBound(BlockCount, BlockSize, RawSize);
316   Записывает в CompressedData значение FUniqueBuffer::Alloc(CompressedDataSize)
317   Возвращает {{}, CompressedData.GetView() + sizeof(FHeader) + MetaSize}
319 Если (ContextIndex == 0)
322   Записывает в CompressedData значение FUniqueBuffer::Alloc(sizeof(FHeader) + MetaSize)
324   Вызывает CompressedBlocks.SetNum(int32(BlockCount))
326 Возвращает {}
```

<a id="sym-1188820"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0202

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 330 · function

```
UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0202(FBlockContext& BlockContext, const int32 BlockIndex)
```

Лямбда AST · строки 330–377

```
329 Захват лямбды — [this, &RawHash, &RawData, RawSize, BlockSize, &CompressedBlocks, &CompressedBlockSizes]
331 Объявляет — const uint64 RawOffset = BlockIndex * BlockSize;
332 Объявляет — const uint64 RawBlockSize = FMath::Min(RawSize - RawOffset, BlockSize);
333 Объявляет — const FMemoryView RawBlock = RawData.ViewOrCopyRange(RawOffset, RawBlockSize, BlockContext.RawBlockCopy);
335 Объявляет — FUniqueBuffer CompressedBlock;
336 Объявляет — FMutableMemoryView CompressedBlockView = BlockContext.CompressedBlocksView;
337 Если (CompressedBlockView.IsEmpty())
340   Записывает в CompressedBlock значение FUniqueBuffer::Alloc(CompressBlockBound(RawBlockSize))
341   Записывает в CompressedBlockView значение CompressedBlock
343 Иначе
346   Вызывает RawHash.Update(RawBlock)
349 Если (!CompressBlock(CompressedBlockView, RawBlock))
351   Завершает вызов без значения
354 Объявляет — uint64 CompressedBlockSize = CompressedBlockView.GetSize();
355 Если (RawBlockSize <= CompressedBlockSize)
358   Записывает в CompressedBlockSize значение RawBlockSize
359   Вызывает CompressedBlockView.CopyFrom(RawBlock)
360   Вызывает CompressedBlockView.LeftInline(CompressedBlockSize)
363 Если (CompressedBlock.IsNull())
366   Обновляет BlockContext.CompressedBlocksView операцией += с CompressedBlockSize
368 Иначе
371   Записывает в CompressedBlocks[BlockIndex] значение FSharedBuffer::MakeView(CompressedBlockView, CompressedBlock.MoveToShared())
375 Вызывает check(CompressedBlockSize > 0)
376 Записывает в CompressedBlockSizes[BlockIndex] значение uint32(CompressedBlockSize)
```

<a id="sym-1188821"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0302

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 380 · function

```
UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0302
```

Лямбда AST · строки 380–389

```
379 Захват лямбды — [&RawHash, &RawData, &BlockContexts]
381 Если (BlockContexts.Num() > 1)
386   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlockEncoder.RawHash)
387   Вызывает RawHash.Update(RawData)
```

<a id="sym-1188822"></a>

## UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0402

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 408 · function

```
UE::CompressedBuffer::Private::FBlockEncoder::Compress::__anonbe071bbb0402(uint32& Size)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — []
408 Записывает в Size значение NETWORK_ORDER32(Size)
```

<a id="sym-1188823"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::GetHeaderSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 429 · function

```
uint64 UE::CompressedBuffer::Private::FBlockDecoder::GetHeaderSize(const FHeader & Header) const
```

AST · строки 429–432

```
431 Возвращает sizeof(FHeader) + sizeof(uint32) * uint64(Header.BlockCount)
```

<a id="sym-1188824"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 434 · prototype

```
bool UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,FMemoryView HeaderView,uint64 RawOffset,FMutableMemoryView RawView,ECompressedBufferDecompressFlags Flags) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188828)

<a id="sym-1188825"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::DecompressToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 435 · prototype

```
FCompositeBuffer UE::CompressedBuffer::Private::FBlockDecoder::DecompressToComposite(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,uint64 RawOffset,uint64 RawSize) const
```

[Разбор связанной реализации](symbols-1189.md#sym-1188837)

<a id="sym-1188826"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::DecompressBlock

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 438 · prototype

```
bool UE::CompressedBuffer::Private::FBlockDecoder::DecompressBlock(FMutableMemoryView RawData,FMemoryView CompressedData) const
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1188827"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 442 · prototype

```
bool UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,FMemoryView HeaderView,uint64 RawOffset,FMutableMemoryView RawView,ECompressedBufferDecompressFlags Flags) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 466](symbols-1189.md#sym-1188828)

<a id="sym-1188828"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 446 · function

```
bool UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,const uint64 RawOffset,const FMutableMemoryView RawView,const ECompressedBufferDecompressFlags Flags) const
```

AST · строки 446–532

```
455 Если (Header.TotalRawSize < RawOffset + RawView.GetSize())
457   Возвращает false
460 Объявляет — const uint32 FirstBlockIndex = uint32(RawOffset >> Header.BlockSizeExponent);
461 Объявляет — const uint32 LastBlockIndex = uint32((RawOffset + RawView.GetSize() - 1) >> Header.BlockSizeExponent);
463 Ветка препроцессора — #if WITH_EDITORONLY_DATA
464   Если (RawView.GetSize() >= ParallelDecodeMinRawSize && LastBlockIndex - FirstBlockIndex > 1 && Source.SupportsParallelRead())
466     Возвращает TryParallelDecompressTo(Context, Source, Header, HeaderView, RawOffset, RawView, Flags)
470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlockDecoder::TryDecompressTo)
472 Объявляет — const uint32* const CompressedBlockSizes = static_cast<const uint32*>(HeaderView.RightChop(sizeof(FHeader)).GetData());
473 Объявляет — uint64 CompressedOffset = sizeof(FHeader) + sizeof(uint32) * uint32(Header.BlockCount) + Algo::TransformAccumulate(MakeArrayView(CompressedBlockSizes, FirstBlockIndex), [](uint32 Size) -> uint64 { return NETWORK_ORDER32(Size); }, uint64(0));
477 Цикл — for (uint32 BlockIndex = FirstBlockIndex; BlockIndex <= LastBlockIndex; ++BlockIndex)
479   Объявляет — const auto BlocksToBytes = [&Header](uint64 BlockCount) -> uint64 { return BlockCount << Header.BlockSizeExponent; };
480   Объявляет — const bool bFirstBlock = (BlockIndex == FirstBlockIndex);
481   Объявляет — const uint64 BlockSize = BlocksToBytes(1);
482   Объявляет — const uint64 RawBlockOffset = bFirstBlock ? RawOffset & (BlockSize - 1) : 0;
483   Объявляет — const uint64 RawBlockSize = FMath::Min(BlockSize, Header.TotalRawSize - BlocksToBytes(BlockIndex));
484   Объявляет — const FMutableMemoryView RawTarget = RawView.Mid(bFirstBlock ? 0 : BlocksToBytes(BlockIndex) - RawOffset, RawBlockSize - RawBlockOffset);
485   Объявляет — const uint32 CompressedBlockSize = NETWORK_ORDER32(CompressedBlockSizes[BlockIndex]);
486   Объявляет — const bool bIsCompressed = CompressedBlockSize < RawBlockSize;
488   Если (bIsCompressed)
490     Если (Context.RawBlockIndex == BlockIndex)
492       Вызывает RawTarget.CopyFrom(Context.RawBlock.GetView().Mid(RawBlockOffset, RawTarget.GetSize()))
494     Иначе
496       Объявляет — FMutableMemoryView RawBlock;
497       Если (RawTarget.GetSize() == RawBlockSize && !EnumHasAnyFlags(Flags, ECompressedBufferDecompressFlags::IntermediateBuffer))
499         Записывает в RawBlock значение RawTarget
501       Иначе
503         Если (Context.RawBlock.GetSize() < RawBlockSize)
505           Записывает в Context.RawBlock значение FUniqueBuffer::Alloc(BlockSize)
507         Записывает в RawBlock значение Context.RawBlock.GetView().Left(RawBlockSize)
508         Записывает в Context.RawBlockIndex значение BlockIndex
511       Объявляет — const FMemoryView CompressedBlock = Source.ReadOrView(CompressedOffset, CompressedBlockSize, Context);
512       Если (CompressedBlock.IsEmpty() || !DecompressBlock(RawBlock, CompressedBlock))
514         Возвращает false
517       Если (RawTarget.GetSize() != RawBlockSize || EnumHasAnyFlags(Flags, ECompressedBufferDecompressFlags::IntermediateBuffer))
519         Вызывает RawTarget.CopyFrom(RawBlock.Mid(RawBlockOffset, RawTarget.GetSize()))
523   Иначе
525     Вызывает Source.Read(CompressedOffset + RawBlockOffset, RawTarget)
528   Обновляет CompressedOffset операцией += с CompressedBlockSize
531 Возвращает true
```

<a id="sym-1188829"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo::__anonbe071bbb0502

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 475 · function

```
uint64 UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo::__anonbe071bbb0502(uint32 Size)
```

Лямбда AST · строки 475–475

```
475 Захват лямбды — []
475 Возвращает NETWORK_ORDER32(Size)
```

<a id="sym-1188830"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo::__anonbe071bbb0602

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 479 · function

```
uint64 UE::CompressedBuffer::Private::FBlockDecoder::TryDecompressTo::__anonbe071bbb0602(uint64 BlockCount)
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — [&Header]
479 Возвращает BlockCount << Header.BlockSizeExponent
```

<a id="sym-1188831"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 535 · function

```
FORCENOINLINE bool UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,const uint64 RawOffset,const FMutableMemoryView RawView,const ECompressedBufferDecompressFlags Flags) const
```

AST · строки 535–651

```
544 Если (Header.TotalRawSize < RawOffset + RawView.GetSize())
546   Возвращает false
549 Объявляет — const uint32 FirstBlockIndex = uint32(RawOffset >> Header.BlockSizeExponent);
550 Объявляет — const uint32 LastBlockIndex = uint32((RawOffset + RawView.GetSize() - 1) >> Header.BlockSizeExponent);
552 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBlockDecoder::TryParallelDecompressTo)
554 Объявляет — const uint32* const CompressedBlockSizes = static_cast<const uint32*>(HeaderView.RightChop(sizeof(FHeader)).GetData());
555 Объявляет — TArray<uint64, TInlineAllocator<64>> CompressedOffsets;
556 Вызывает CompressedOffsets.Reserve(LastBlockIndex - FirstBlockIndex + 1)
557 Вызывает CompressedOffsets.Add(sizeof(FHeader) + sizeof(uint32) * uint32(Header.BlockCount) + Algo::TransformAccumulate(MakeArrayView(CompressedBlockSizes, FirstBlockIndex), [](uint32 Size) -> uint64 { return NETWORK_ORDER32(Size); }, uint64(0)))
560 Цикл — for (uint32 BlockIndex = FirstBlockIndex; BlockIndex < LastBlockIndex; ++BlockIndex)
562   Вызывает CompressedOffsets.Add(CompressedOffsets.Last() + NETWORK_ORDER32(CompressedBlockSizes[BlockIndex]))
565 Объявляет — const auto TryDecompressBlock = [this, &Source, &Header, RawOffset, RawView, Flags, CompressedBlockSizes, CompressedOffsets = CompressedOffsets.GetData(), FirstBlockIndex](FDecoderContext& Context, const uint32 BlockIndex) { const auto BlocksToBytes = [&Header](uint64 BlockCount) -> uint64 { return BlockCount << Header.BlockSizeExponent; }; const bool bFirstBlock = (BlockIndex == FirstBlockIndex); const uint64 BlockSize = BlocksToBytes(1); const uint64 RawBlockOffset = bFirstBlock ? RawOffset & (BlockSize - 1) : 0; const uint64 RawBlockSize = FMath::Min(BlockSize, Header.TotalRawSize - BlocksToBytes(BlockIndex)); const FMutableMemoryView RawTarget = RawView.Mid(bFirstBlock ? 0 : BlocksToBytes(BlockIndex) - RawOffset, RawBlockSize - RawBlockOffset); const uint64 CompressedOffset = CompressedOffsets[BlockIndex - FirstBlockIndex]; const uint32 CompressedBlockSize = NETWORK_ORDER32(CompressedBlockSizes[BlockIndex]); const bool bIsCompressed = CompressedBlockSize < RawBlockSize; if (bIsCompressed) { if (Context.RawBlockIndex == BlockIndex) { RawTarget.CopyFrom(Context.RawBlock.GetView().Mid(RawBlockOffset, RawTarget.GetSize())); } else { FMutableMemoryView RawBlock; if (RawTarget.GetSize() == RawBlockSize && !EnumHasAnyFlags(Flags, ECompressedBufferDecompressFlags::IntermediateBuffer)) { RawBlock = RawTarget; } else { if (Context.RawBlock.GetSize() < RawBlockSize) { Context.RawBlock = FUniqueBuffer::Alloc(BlockSize); } RawBlock = Context.RawBlock.GetView().Left(RawBlockSize); Context.RawBlockIndex = BlockIndex; } const FMemoryView CompressedBlock = Source.ReadOrView(CompressedOffset, CompressedBlockSize, Context); if (CompressedBlock.IsEmpty() || !DecompressBlock(RawBlock, CompressedBlock)) { return false; } if (RawTarget.GetSize() != RawBlockSize || EnumHasAnyFlags(Flags, ECompressedBufferDecompressFlags::IntermediateBuffer)) { RawTarget.CopyFrom(RawBlock.Mid(RawBlockOffset, RawTarget.GetSize())); } } } else { Source.Read(CompressedOffset + RawBlockOffset, RawTarget); } return true; };
621 Объявляет — std::atomic<bool> bSuccess = true;
623 Объявляет — TArray<FDecoderContext, TInlineAllocator<16>> ParallelContexts;
625 Объявляет — const int32 ParallelBlockCount = int32(LastBlockIndex - FirstBlockIndex - 1);
627 Объявляет — const int32 ParallelMinBatchSize = (Header.BlockSizeExponent < 20) ? (1 << (20 - Header.BlockSizeExponent)) : 1;
629 Объявляет — static const int32 MaxTaskCount = FMath::Max(3, FPlatformMisc::NumberOfCoresIncludingHyperthreads() / 4);
631 Вызывает ParallelContexts.SetNum(FMath::Min(MaxTaskCount, ParallelBlockCount))
632 Вызывает ParallelForWithPreWorkWithExistingTaskContext(TEXT("BlockDecoder.TryDecompressTo.PF"), MakeArrayView(ParallelContexts), ParallelBlockCount, ParallelMinBatchSize, [&TryDecompressBlock, &bSuccess, FirstBlockIndex](FDecoderContext& TaskContext, const int32 ParallelBlockIndex) { if (!TryDecompressBlock(TaskContext, uint32(ParallelBlockIndex + FirstBlockIndex + 1))) { bSuccess.store(false, std::memory_order_relaxed); } }, [&TryDecompressBlock, &bSuccess, &Context, FirstBlockIndex, LastBlockIndex] { if (!TryDecompressBlock(Context, FirstBlockIndex) || !TryDecompressBlock(Context, LastBlockIndex)) { bSuccess.store(false, std::memory_order_relaxed); } }, EParallelForFlags::Unbalanced)
650 Возвращает bSuccess.load(std::memory_order_relaxed)
```

<a id="sym-1188832"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0702

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 559 · function

```
uint64 UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0702(uint32 Size)
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — []
559 Возвращает NETWORK_ORDER32(Size)
```

<a id="sym-1188833"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0802

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 566 · function

```
UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0802(FDecoderContext& Context, const uint32 BlockIndex)
```

Лямбда AST · строки 566–618

```
565 Захват лямбды — [this, &Source, &Header, RawOffset, RawView, Flags, CompressedBlockSizes, CompressedOffsets = CompressedOffsets.GetData(), FirstBlockIndex]
567 Объявляет — const auto BlocksToBytes = [&Header](uint64 BlockCount) -> uint64 { return BlockCount << Header.BlockSizeExponent; };
568 Объявляет — const bool bFirstBlock = (BlockIndex == FirstBlockIndex);
569 Объявляет — const uint64 BlockSize = BlocksToBytes(1);
570 Объявляет — const uint64 RawBlockOffset = bFirstBlock ? RawOffset & (BlockSize - 1) : 0;
571 Объявляет — const uint64 RawBlockSize = FMath::Min(BlockSize, Header.TotalRawSize - BlocksToBytes(BlockIndex));
572 Объявляет — const FMutableMemoryView RawTarget = RawView.Mid(bFirstBlock ? 0 : BlocksToBytes(BlockIndex) - RawOffset, RawBlockSize - RawBlockOffset);
573 Объявляет — const uint64 CompressedOffset = CompressedOffsets[BlockIndex - FirstBlockIndex];
574 Объявляет — const uint32 CompressedBlockSize = NETWORK_ORDER32(CompressedBlockSizes[BlockIndex]);
575 Объявляет — const bool bIsCompressed = CompressedBlockSize < RawBlockSize;
577 Если (bIsCompressed)
579   Если (Context.RawBlockIndex == BlockIndex)
581     Вызывает RawTarget.CopyFrom(Context.RawBlock.GetView().Mid(RawBlockOffset, RawTarget.GetSize()))
583   Иначе
585     Объявляет — FMutableMemoryView RawBlock;
586     Если (RawTarget.GetSize() == RawBlockSize && !EnumHasAnyFlags(Flags, ECompressedBufferDecompressFlags::IntermediateBuffer))
588       Записывает в RawBlock значение RawTarget
590     Иначе
592       Если (Context.RawBlock.GetSize() < RawBlockSize)
594         Записывает в Context.RawBlock значение FUniqueBuffer::Alloc(BlockSize)
596       Записывает в RawBlock значение Context.RawBlock.GetView().Left(RawBlockSize)
597       Записывает в Context.RawBlockIndex значение BlockIndex
600     Объявляет — const FMemoryView CompressedBlock = Source.ReadOrView(CompressedOffset, CompressedBlockSize, Context);
601     Если (CompressedBlock.IsEmpty() || !DecompressBlock(RawBlock, CompressedBlock))
603       Возвращает false
606     Если (RawTarget.GetSize() != RawBlockSize || EnumHasAnyFlags(Flags, ECompressedBufferDecompressFlags::IntermediateBuffer))
608       Вызывает RawTarget.CopyFrom(RawBlock.Mid(RawBlockOffset, RawTarget.GetSize()))
612 Иначе
614   Вызывает Source.Read(CompressedOffset + RawBlockOffset, RawTarget)
617 Возвращает true
```

<a id="sym-1188834"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0802::__anonbe071bbb0902

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 567 · function

```
uint64 UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0802::__anonbe071bbb0902(uint64 BlockCount)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — [&Header]
567 Возвращает BlockCount << Header.BlockSizeExponent
```

<a id="sym-1188835"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0a02

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 635 · function

```
UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0a02(FDecoderContext& TaskContext, const int32 ParallelBlockIndex)
```

Лямбда AST · строки 635–640

```
634 Захват лямбды — [&TryDecompressBlock, &bSuccess, FirstBlockIndex]
636 Если (!TryDecompressBlock(TaskContext, uint32(ParallelBlockIndex + FirstBlockIndex + 1)))
638   Вызывает bSuccess.store(false, std::memory_order_relaxed)
```

<a id="sym-1188836"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0b02

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 642 · function

```
UE::CompressedBuffer::Private::FBlockDecoder::TryParallelDecompressTo::__anonbe071bbb0b02
```

Лямбда AST · строки 642–647

```
641 Захват лямбды — [&TryDecompressBlock, &bSuccess, &Context, FirstBlockIndex, LastBlockIndex]
643 Если (!TryDecompressBlock(Context, FirstBlockIndex) || !TryDecompressBlock(Context, LastBlockIndex))
645   Вызывает bSuccess.store(false, std::memory_order_relaxed)
```

<a id="sym-1188837"></a>

## UE::CompressedBuffer::Private::FBlockDecoder::DecompressToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 654 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::FBlockDecoder::DecompressToComposite(FDecoderContext & Context,const FDecoderSource & Source,const FHeader & Header,const FMemoryView HeaderView,const uint64 RawOffset,const uint64 RawSize) const
```

AST · строки 654–668

```
662 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(RawSize);
663 Если (TryDecompressTo(Context, Source, Header, HeaderView, RawOffset, Buffer, ECompressedBufferDecompressFlags::None))
665   Возвращает FCompositeBuffer(Buffer.MoveToShared())
667 Возвращает FCompositeBuffer()
```

<a id="sym-1188838"></a>

## UE::CompressedBuffer::Private::FOodleEncoder::FOodleEncoder

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 675 · function

```
UE::CompressedBuffer::Private::FOodleEncoder::FOodleEncoder(ECompressedBufferCompressor InCompressor,ECompressedBufferCompressionLevel InCompressionLevel)
```

AST · строки 675–679

```
676 Инициализирует — : Compressor(InCompressor) , CompressionLevel(InCompressionLevel)
678 Пустое тело функции.
```

<a id="sym-1188839"></a>

## UE::CompressedBuffer::Private::FOodleEncoder::GetMethod

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 682 · function

```
EMethod UE::CompressedBuffer::Private::FOodleEncoder::GetMethod() const
```

AST · строки 682–682

```
682 Возвращает EMethod::Oodle
```

<a id="sym-1188840"></a>

## UE::CompressedBuffer::Private::FOodleEncoder::GetCompressor

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 683 · function

```
uint8 UE::CompressedBuffer::Private::FOodleEncoder::GetCompressor() const
```

Возвращает результат uint8 с аргументами Compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–683

```
683 Возвращает uint8(Compressor)
```

<a id="sym-1188841"></a>

## UE::CompressedBuffer::Private::FOodleEncoder::GetCompressionLevel

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 684 · function

```
uint8 UE::CompressedBuffer::Private::FOodleEncoder::GetCompressionLevel() const
```

Возвращает результат uint8 с аргументами CompressionLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–684

```
684 Возвращает uint8(CompressionLevel)
```

<a id="sym-1188842"></a>

## UE::CompressedBuffer::Private::FOodleEncoder::CompressBlockBound

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 686 · function

```
uint64 UE::CompressedBuffer::Private::FOodleEncoder::CompressBlockBound(uint64 RawSize) const
```

AST · строки 686–689

```
688 Возвращает uint64(FOodleDataCompression::CompressedBufferSizeNeeded(int64(RawSize)))
```

<a id="sym-1188843"></a>

## UE::CompressedBuffer::Private::FOodleEncoder::CompressBlock

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 691 · function

```
bool UE::CompressedBuffer::Private::FOodleEncoder::CompressBlock(FMutableMemoryView & CompressedData,const FMemoryView RawData) const
```

AST · строки 691–699

```
693 Объявляет — const int64 Size = FOodleDataCompression::Compress( CompressedData.GetData(), uint64(CompressedData.GetSize()), RawData.GetData(), int64(RawData.GetSize()), Compressor, CompressionLevel);
697 Вызывает CompressedData.LeftInline(uint64(Size))
698 Возвращает Size > 0
```

<a id="sym-1188844"></a>

## UE::CompressedBuffer::Private::FOodleDecoder::DecompressBlock

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 709 · function

```
bool UE::CompressedBuffer::Private::FOodleDecoder::DecompressBlock(const FMutableMemoryView RawData,const FMemoryView CompressedData) const
```

AST · строки 709–714

```
711 Возвращает FOodleDataCompression::Decompress( RawData.GetData(), int64(RawData.GetSize()), CompressedData.GetData(), int64(CompressedData.GetSize()))
```

<a id="sym-1188845"></a>

## UE::CompressedBuffer::Private::FLZ4Encoder::GetMethod

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 722 · function

```
EMethod UE::CompressedBuffer::Private::FLZ4Encoder::GetMethod() const
```

AST · строки 722–722

```
722 Возвращает EMethod::LZ4
```

<a id="sym-1188846"></a>

## UE::CompressedBuffer::Private::FLZ4Encoder::GetCompressor

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 723 · function

```
uint8 UE::CompressedBuffer::Private::FLZ4Encoder::GetCompressor() const
```

AST · строки 723–723

```
723 Возвращает 0
```

<a id="sym-1188847"></a>

## UE::CompressedBuffer::Private::FLZ4Encoder::GetCompressionLevel

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 724 · function

```
uint8 UE::CompressedBuffer::Private::FLZ4Encoder::GetCompressionLevel() const
```

AST · строки 724–724

```
724 Возвращает 0
```

<a id="sym-1188848"></a>

## UE::CompressedBuffer::Private::FLZ4Encoder::CompressBlockBound

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 726 · function

```
uint64 UE::CompressedBuffer::Private::FLZ4Encoder::CompressBlockBound(uint64 RawSize) const
```

AST · строки 726–733

```
728 Если (RawSize <= LZ4_MAX_INPUT_SIZE)
730   Возвращает uint64(LZ4_compressBound(int(RawSize)))
732 Возвращает 0
```

<a id="sym-1188849"></a>

## UE::CompressedBuffer::Private::FLZ4Encoder::CompressBlock

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 735 · function

```
bool UE::CompressedBuffer::Private::FLZ4Encoder::CompressBlock(FMutableMemoryView & CompressedData,const FMemoryView RawData) const
```

AST · строки 735–746

```
737 Если (RawData.GetSize() <= LZ4_MAX_INPUT_SIZE)
739   Объявляет — const int Size = LZ4_compress_default( static_cast<const char*>(RawData.GetData()), static_cast<char*>(CompressedData.GetData()), int(RawData.GetSize()), int(FMath::Min<uint64>(CompressedData.GetSize(), MAX_int32)));
742   Вызывает CompressedData.LeftInline(uint64(Size))
743   Возвращает Size > 0
745 Возвращает false
```

<a id="sym-1188850"></a>

## UE::CompressedBuffer::Private::FLZ4Decoder::DecompressBlock

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 752 · function

```
bool UE::CompressedBuffer::Private::FLZ4Decoder::DecompressBlock(const FMutableMemoryView RawData,const FMemoryView CompressedData) const
```

AST · строки 752–764

```
754 Если (CompressedData.GetSize() <= MAX_int32)
756   Объявляет — const int Size = LZ4_decompress_safe( static_cast<const char*>(CompressedData.GetData()), static_cast<char*>(RawData.GetData()), int(CompressedData.GetSize()), int(FMath::Min<uint64>(RawData.GetSize(), LZ4_MAX_INPUT_SIZE)));
761   Возвращает uint64(Size) == RawData.GetSize()
763 Возвращает false
```

<a id="sym-1188851"></a>

## UE::CompressedBuffer::Private::GetDecoder

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 769 · function

```
const FDecoder * UE::CompressedBuffer::Private::GetDecoder(const EMethod Method)
```

AST · строки 769–785

```
771 Объявляет — static FNoneDecoder None;
772 Объявляет — static FOodleDecoder Oodle;
773 Объявляет — static FLZ4Decoder LZ4;
774 Выбор ветви — switch (Method)
776   Ветка default
777     Возвращает nullptr
778   Ветка EMethod::None
779     Возвращает &None
780   Ветка EMethod::Oodle
781     Возвращает &Oodle
782   Ветка EMethod::LZ4
783     Возвращает &LZ4
```

<a id="sym-1188852"></a>

## UE::CompressedBuffer::Private::ValidBufferOrEmpty

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 788 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::ValidBufferOrEmpty(BufferType && CompressedData)
```

AST · строки 788–791

```
790 Возвращает FHeader::IsValid(CompressedData) ? FCompositeBuffer(Forward<BufferType>(CompressedData)) : FCompositeBuffer()
```

<a id="sym-1188853"></a>

## UE::CompressedBuffer::Private::FHeader::IsValid

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 795 · function

```
bool UE::CompressedBuffer::Private::FHeader::IsValid(const FCompositeBuffer & CompressedData)
```

AST · строки 795–815

```
797 Объявляет — const uint64 CompressedDataSize = CompressedData.GetSize();
798 Если (sizeof(FHeader) <= CompressedDataSize)
800   Объявляет — const FHeader Header = Read(CompressedData);
801   Если (Header.Magic == FHeader::ExpectedMagic && Header.TotalCompressedSize <= CompressedDataSize)
803     Если (const FDecoder* const Decoder = GetDecoder(Header.Method))
805       Объявляет — FUniqueBuffer HeaderCopy;
806       Объявляет — const FMemoryView HeaderView = CompressedData.ViewOrCopyRange(0, Decoder->GetHeaderSize(Header), HeaderCopy);
807       Если (Header.Crc32 == FHeader::CalculateCrc32(HeaderView))
809         Возвращает true
814 Возвращает false
```

<a id="sym-1188854"></a>

## UE::CompressedBuffer::Private::TryReadHeader

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 819 · function

```
bool UE::CompressedBuffer::Private::TryReadHeader(FDecoderContext & Context,FArchive & Ar,FHeader & OutHeader,FMemoryView & OutHeaderView)
```

AST · строки 819–866

```
821 Если (Context.HeaderOffset != MAX_uint64)
823   Записывает в OutHeaderView значение Context.Header.GetView().Left(Context.HeaderSize)
824   Вызывает MakeMemoryView(&OutHeader, &OutHeader + 1).CopyFrom(OutHeaderView.Left(sizeof(FHeader)))
825   Вызывает OutHeader.ByteSwap()
826   Возвращает true
829 Вызывает check(Ar.IsLoading())
830 Объявляет — const int64 Offset = Ar.Tell();
831 Если (Offset == INDEX_NONE)
833   Возвращает false
836 Объявляет — FHeader& Header = OutHeader;
837 Вызывает Ar.Serialize(&Header, sizeof(FHeader))
838 Вызывает Header.ByteSwap()
840 Если (const FDecoder* const Decoder = GetDecoder(Header.Method); Decoder && Header.Magic == FHeader::ExpectedMagic)
842   Объявляет — const uint64 HeaderSize = Decoder->GetHeaderSize(Header);
843   Если (Context.Header.GetSize() < HeaderSize)
845     Записывает в Context.Header значение FUniqueBuffer::Alloc(FMath::Max(FMath::RoundUpToPowerOfTwo64(HeaderSize), DefaultHeaderSize))
848   Объявляет — const FMutableMemoryView HeaderView = Context.Header.GetView().Left(HeaderSize);
849   Объявляет — const FMutableMemoryView HeaderTail = HeaderView.CopyFrom(MakeMemoryView(&Header, &Header + 1));
850   Вызывает Ar.Serialize(HeaderTail.GetData(), int64(HeaderTail.GetSize()))
852   Объявляет — FHeader* const HeaderCopy = static_cast<FHeader*>(HeaderView.GetData());
853   Вызывает HeaderCopy->ByteSwap()
854   Если (Header.Crc32 == FHeader::CalculateCrc32(HeaderView))
856     Записывает в Context.HeaderOffset значение uint64(Offset)
857     Записывает в Context.HeaderSize значение HeaderSize
858     Записывает в Context.HeaderCrc32 значение Header.Crc32
859     Записывает в Context.RawBlockIndex значение MAX_uint32
860     Записывает в OutHeaderView значение HeaderView
861     Возвращает true
865 Возвращает false
```

<a id="sym-1188855"></a>

## UE::CompressedBuffer::Private::TryReadHeader

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 868 · function

```
bool UE::CompressedBuffer::Private::TryReadHeader(FDecoderContext & Context,const FCompositeBuffer & Buffer,FHeader & OutHeader,FMemoryView & OutHeaderView)
```

AST · строки 868–907

```
870 Если (Context.HeaderOffset != MAX_uint64)
872   Записывает в OutHeaderView значение Buffer.ViewOrCopyRange(Context.HeaderOffset, Context.HeaderSize, Context.Header)
873   Вызывает MakeMemoryView(&OutHeader, &OutHeader + 1).CopyFrom(OutHeaderView.Left(sizeof(FHeader)))
874   Вызывает OutHeader.ByteSwap()
875   Возвращает true
878 Если (Buffer.GetSize() < sizeof(FHeader))
880   Возвращает false
883 Объявляет — FHeader& Header = OutHeader;
884 Вызывает Buffer.CopyTo(MakeMemoryView(&Header, &Header + 1))
885 Вызывает Header.ByteSwap()
887 Если (const FDecoder* const Decoder = GetDecoder(Header.Method); Decoder && Header.Magic == FHeader::ExpectedMagic)
889   Объявляет — const uint64 HeaderSize = Decoder->GetHeaderSize(Header);
890   Объявляет — const FMemoryView HeaderView = Buffer.ViewOrCopyRange(0, HeaderSize, Context.Header, [](uint64 Size) { return FUniqueBuffer::Alloc(FMath::Max(FMath::RoundUpToPowerOfTwo64(Size), DefaultHeaderSize)); });
892   Если (Header.Crc32 == FHeader::CalculateCrc32(HeaderView))
894     Записывает в Context.HeaderOffset значение 0
895     Записывает в Context.HeaderSize значение HeaderSize
896     Если (Context.HeaderCrc32 != Header.Crc32 || Header.RawHash.IsZero())
898       Записывает в Context.HeaderCrc32 значение Header.Crc32
899       Записывает в Context.RawBlockIndex значение MAX_uint32
901     Записывает в OutHeaderView значение HeaderView
902     Возвращает true
906 Возвращает false
```

<a id="sym-1188856"></a>

## UE::CompressedBuffer::Private::TryReadHeader::__anonbe071bbb0c02

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 891 · function

```
UE::CompressedBuffer::Private::TryReadHeader::__anonbe071bbb0c02(uint64 Size)
```

Лямбда AST · строки 891–891

```
891 Захват лямбды — []
891 Возвращает FUniqueBuffer::Alloc(FMath::Max(FMath::RoundUpToPowerOfTwo64(Size), DefaultHeaderSize))
```

<a id="sym-1188857"></a>

## UE::CompressedBuffer::Private::FArchiveDecoderSource::FArchiveDecoderSource

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 914 · function

```
UE::CompressedBuffer::Private::FArchiveDecoderSource::FArchiveDecoderSource(FArchive & InArchive,const uint64 InBaseOffset)
```

AST · строки 914–918

```
915 Инициализирует — : Archive(InArchive) , BaseOffset(InBaseOffset)
917 Пустое тело функции.
```

<a id="sym-1188858"></a>

## UE::CompressedBuffer::Private::FArchiveDecoderSource::SupportsParallelRead

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 920 · function

```
bool UE::CompressedBuffer::Private::FArchiveDecoderSource::SupportsParallelRead() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 920–923

```
922 Возвращает false
```

<a id="sym-1188859"></a>

## UE::CompressedBuffer::Private::FArchiveDecoderSource::Read

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 925 · function

```
bool UE::CompressedBuffer::Private::FArchiveDecoderSource::Read(uint64 Offset,FMutableMemoryView Data) const
```

AST · строки 925–930

```
927 Вызывает Archive.Seek(int64(BaseOffset + Offset))
928 Вызывает Archive.Serialize(Data.GetData(), int64(Data.GetSize()))
929 Возвращает !Archive.IsError()
```

<a id="sym-1188860"></a>

## UE::CompressedBuffer::Private::FArchiveDecoderSource::ReadOrView

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 932 · function

```
FMemoryView UE::CompressedBuffer::Private::FArchiveDecoderSource::ReadOrView(const uint64 Offset,const uint64 Size,FDecoderContext & Context) const
```

AST · строки 932–940

```
934 Если (Context.CompressedBlock.GetSize() < Size)
936   Записывает в Context.CompressedBlock значение FUniqueBuffer::Alloc(FMath::Max(FMath::RoundUpToPowerOfTwo64(Size), DefaultBlockSize))
938 Объявляет — const FMutableMemoryView View = Context.CompressedBlock.GetView().Left(Size);
939 Возвращает Read(Offset, View) ? View : FMemoryView()
```

<a id="sym-1188861"></a>

## UE::CompressedBuffer::Private::FArchiveDecoderSource::ReadToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 942 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::FArchiveDecoderSource::ReadToComposite(const uint64 Offset,const uint64 Size) const
```

AST · строки 942–950

```
944 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(Size);
945 Если (Read(Offset, Buffer))
947   Возвращает FCompositeBuffer(Buffer.MoveToShared())
949 Возвращает FCompositeBuffer()
```

<a id="sym-1188862"></a>

## UE::CompressedBuffer::Private::FBufferDecoderSource::FBufferDecoderSource

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 960 · function

```
UE::CompressedBuffer::Private::FBufferDecoderSource::FBufferDecoderSource(const FCompositeBuffer & InBuffer)
```

AST · строки 960–963

```
961 Инициализирует — : Buffer(InBuffer)
962 Пустое тело функции.
```

<a id="sym-1188863"></a>

## UE::CompressedBuffer::Private::FBufferDecoderSource::SupportsParallelRead

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 965 · function

```
bool UE::CompressedBuffer::Private::FBufferDecoderSource::SupportsParallelRead() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 965–968

```
967 Возвращает true
```

<a id="sym-1188864"></a>

## UE::CompressedBuffer::Private::FBufferDecoderSource::Read

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 970 · function

```
bool UE::CompressedBuffer::Private::FBufferDecoderSource::Read(const uint64 Offset,const FMutableMemoryView Data) const
```

AST · строки 970–978

```
972 Если (Offset + Data.GetSize() <= Buffer.GetSize())
974   Вызывает Buffer.CopyTo(Data, Offset)
975   Возвращает true
977 Возвращает false
```

<a id="sym-1188865"></a>

## UE::CompressedBuffer::Private::FBufferDecoderSource::ReadOrView

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 980 · function

```
FMemoryView UE::CompressedBuffer::Private::FBufferDecoderSource::ReadOrView(const uint64 Offset,const uint64 Size,FDecoderContext & Context) const
```

AST · строки 980–986

```
982 Возвращает Buffer.ViewOrCopyRange(Offset, Size, Context.CompressedBlock, [](uint64 BufferSize) -> FUniqueBuffer { return FUniqueBuffer::Alloc(FMath::Max(FMath::RoundUpToPowerOfTwo64(BufferSize), DefaultBlockSize)); })
```

<a id="sym-1188866"></a>

## UE::CompressedBuffer::Private::FBufferDecoderSource::ReadOrView::__anonbe071bbb0d02

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 983 · function

```
FUniqueBuffer UE::CompressedBuffer::Private::FBufferDecoderSource::ReadOrView::__anonbe071bbb0d02(uint64 BufferSize)
```

Лямбда AST · строки 983–985

```
982 Захват лямбды — []
984 Возвращает FUniqueBuffer::Alloc(FMath::Max(FMath::RoundUpToPowerOfTwo64(BufferSize), DefaultBlockSize))
```

<a id="sym-1188867"></a>

## UE::CompressedBuffer::Private::FBufferDecoderSource::ReadToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 988 · function

```
FCompositeBuffer UE::CompressedBuffer::Private::FBufferDecoderSource::ReadToComposite(const uint64 Offset,const uint64 Size) const
```

AST · строки 988–991

```
990 Возвращает Buffer.Mid(Offset, Size).MakeOwned()
```

<a id="sym-1188868"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1003 · function

```
FCompressedBuffer FCompressedBuffer::Compress(const FCompositeBuffer & RawData)
```

Возвращает результат Compress с аргументами RawData, ECompressedBufferCompressor::Mermaid, ECompressedBufferCompressionLevel::VeryFast. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1006

```
1005 Возвращает Compress(RawData, ECompressedBufferCompressor::Mermaid, ECompressedBufferCompressionLevel::VeryFast)
```

<a id="sym-1188869"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1008 · function

```
FCompressedBuffer FCompressedBuffer::Compress(const FSharedBuffer & RawData)
```

AST · строки 1008–1011

```
1010 Возвращает Compress(FCompositeBuffer(RawData))
```

<a id="sym-1188870"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1013 · function

```
FCompressedBuffer FCompressedBuffer::Compress(const FCompositeBuffer & RawData,const ECompressedBufferCompressor Compressor,const ECompressedBufferCompressionLevel CompressionLevel,uint64 BlockSize)
```

AST · строки 1013–1036

```
1019 Объявляет — using namespace UE::CompressedBuffer::Private;
1021 Если (BlockSize == 0)
1023   Записывает в BlockSize значение DefaultBlockSize
1026 Объявляет — FCompressedBuffer Local;
1027 Если (CompressionLevel != ECompressedBufferCompressionLevel::None)
1029   Записывает в Local.CompressedData значение FOodleEncoder(Compressor, CompressionLevel).Compress(RawData, BlockSize)
1031 Если (Local.CompressedData.IsNull())
1033   Записывает в Local.CompressedData значение FNoneEncoder().Compress(RawData, BlockSize)
1035 Возвращает Local
```

<a id="sym-1188871"></a>

## FCompressedBuffer::Compress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1038 · function

```
FCompressedBuffer FCompressedBuffer::Compress(const FSharedBuffer & RawData,const ECompressedBufferCompressor Compressor,const ECompressedBufferCompressionLevel CompressionLevel,const uint64 BlockSize)
```

AST · строки 1038–1045

```
1044 Возвращает Compress(FCompositeBuffer(RawData), Compressor, CompressionLevel, BlockSize)
```

<a id="sym-1188872"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1047 · function

```
FCompressedBuffer FCompressedBuffer::FromCompressed(const FCompositeBuffer & InCompressedData)
```

AST · строки 1047–1052

```
1049 Объявляет — FCompressedBuffer Local;
1050 Записывает в Local.CompressedData значение UE::CompressedBuffer::Private::ValidBufferOrEmpty(InCompressedData)
1051 Возвращает Local
```

<a id="sym-1188873"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1054 · function

```
FCompressedBuffer FCompressedBuffer::FromCompressed(FCompositeBuffer && InCompressedData)
```

AST · строки 1054–1059

```
1056 Объявляет — FCompressedBuffer Local;
1057 Записывает в Local.CompressedData значение UE::CompressedBuffer::Private::ValidBufferOrEmpty(MoveTemp(InCompressedData))
1058 Возвращает Local
```

<a id="sym-1188874"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1061 · function

```
FCompressedBuffer FCompressedBuffer::FromCompressed(const FSharedBuffer & InCompressedData)
```

AST · строки 1061–1066

```
1063 Объявляет — FCompressedBuffer Local;
1064 Записывает в Local.CompressedData значение UE::CompressedBuffer::Private::ValidBufferOrEmpty(InCompressedData)
1065 Возвращает Local
```

<a id="sym-1188875"></a>

## FCompressedBuffer::FromCompressed

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1068 · function

```
FCompressedBuffer FCompressedBuffer::FromCompressed(FSharedBuffer && InCompressedData)
```

AST · строки 1068–1073

```
1070 Объявляет — FCompressedBuffer Local;
1071 Записывает в Local.CompressedData значение UE::CompressedBuffer::Private::ValidBufferOrEmpty(MoveTemp(InCompressedData))
1072 Возвращает Local
```

<a id="sym-1188876"></a>

## FCompressedBuffer::Load

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1075 · function

```
FCompressedBuffer FCompressedBuffer::Load(FArchive & Ar)
```

AST · строки 1075–1102

```
1077 Объявляет — using namespace UE::CompressedBuffer::Private;
1078 Вызывает check(Ar.IsLoading())
1080 Объявляет — FHeader Header;
1081 Вызывает Ar.Serialize(&Header, sizeof(FHeader))
1082 Вызывает Header.ByteSwap()
1084 Объявляет — FCompressedBuffer Local;
1085 Объявляет — constexpr uint64 MaxCompressedSize = uint64(1) << 48;
1086 Если (Header.Magic == Header.ExpectedMagic && Header.TotalCompressedSize >= sizeof(FHeader) && Header.TotalCompressedSize <= MaxCompressedSize)
1088   Объявляет — FUniqueBuffer MutableBuffer = FUniqueBuffer::Alloc(Header.TotalCompressedSize);
1089   Вызывает Header.ByteSwap()
1090   Объявляет — const FMutableMemoryView MutableView = MutableBuffer.GetView().CopyFrom(MakeMemoryView(&Header, &Header + 1));
1091   Вызывает Ar.Serialize(MutableView.GetData(), int64(MutableView.GetSize()))
1092   Если (!Ar.IsError())
1094     Записывает в Local.CompressedData значение ValidBufferOrEmpty(MutableBuffer.MoveToShared())
1097 Если (Local.IsNull())
1099   Вызывает Ar.SetError()
1101 Возвращает Local
```

<a id="sym-1188877"></a>

## FCompressedBuffer::Save

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1104 · function

```
void FCompressedBuffer::Save(FArchive & Ar) const
```

AST · строки 1104–1112

```
1106 Вызывает check(Ar.IsSaving())
1107 Вызывает checkf(!CompressedData.IsNull(), TEXT("Serializing a null compressed buffer is not supported."))
1108 Перебор — for (const FSharedBuffer& Segment : CompressedData.GetSegments())
1110   Вызывает Ar.Serialize(const_cast<void*>(Segment.GetData()), int64(Segment.GetSize()))
```

<a id="sym-1188878"></a>

## FCompressedBuffer::GetCompressedSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1114 · function

```
uint64 FCompressedBuffer::GetCompressedSize() const
```

Возвращает результат CompressedData.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1117

```
1116 Возвращает CompressedData.GetSize()
```

<a id="sym-1188879"></a>

## FCompressedBuffer::GetRawSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1119 · function

```
uint64 FCompressedBuffer::GetRawSize() const
```

AST · строки 1119–1122

```
1121 Возвращает CompressedData ? UE::CompressedBuffer::Private::FHeader::Read(CompressedData).TotalRawSize : 0
```

<a id="sym-1188880"></a>

## FCompressedBuffer::GetRawHash

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1124 · function

```
FIoHash FCompressedBuffer::GetRawHash() const
```

AST · строки 1124–1127

```
1126 Возвращает CompressedData ? UE::CompressedBuffer::Private::FHeader::Read(CompressedData).RawHash : FIoHash()
```

<a id="sym-1188881"></a>

## FCompressedBuffer::TryGetCompressParameters

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1129 · function

```
bool FCompressedBuffer::TryGetCompressParameters(ECompressedBufferCompressor & OutCompressor,ECompressedBufferCompressionLevel & OutCompressionLevel,uint64 & OutBlockSize) const
```

AST · строки 1129–1140

```
1134 Объявляет — using namespace UE::CompressedBuffer::Private;
1135 Если (CompressedData)
1137   Возвращает FHeader::Read(CompressedData).TryGetCompressParameters(OutCompressor, OutCompressionLevel, OutBlockSize)
1139 Возвращает false
```

<a id="sym-1188882"></a>

## FCompressedBuffer::TryDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1142 · function

```
bool FCompressedBuffer::TryDecompressTo(const FMutableMemoryView RawView,ECompressedBufferDecompressFlags Flags) const
```

AST · строки 1142–1149

```
1144 Если (CompressedData && RawView.GetSize() == GetRawSize())
1146   Возвращает FCompressedBufferReader(*this).TryDecompressTo(RawView, 0, Flags)
1148 Возвращает false
```

<a id="sym-1188883"></a>

## FCompressedBuffer::Decompress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1151 · function

```
FSharedBuffer FCompressedBuffer::Decompress() const
```

AST · строки 1151–1158

```
1153 Если (CompressedData)
1155   Возвращает FCompressedBufferReader(*this).Decompress()
1157 Возвращает FSharedBuffer()
```

<a id="sym-1188884"></a>

## FCompressedBuffer::DecompressToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1160 · function

```
FCompositeBuffer FCompressedBuffer::DecompressToComposite() const
```

AST · строки 1160–1167

```
1162 Если (CompressedData)
1164   Возвращает FCompressedBufferReader(*this).DecompressToComposite()
1166 Возвращает FCompositeBuffer()
```

<a id="sym-1188885"></a>

## operator <<

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1171 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedBuffer & Buffer)
```

Границы Ctags · строки 1171–1182

```
1173 Если (Ar.IsLoading())
1175   Записывает в Buffer значение FCompressedBuffer::Load(Ar)
1177 Иначе
1179   Вызывает Buffer.Save(Ar)
1181 Возвращает Ar
```

<a id="sym-1188886"></a>

## FCompressedBufferReader::FCompressedBufferReader

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1186 · function

```
FCompressedBufferReader::FCompressedBufferReader(FArchive & Archive)
```

Передаёт управление SetSource с аргументами Archive. Сам вызов записан как отдельная инструкция.

AST · строки 1186–1189

```
1188 Вызывает SetSource(Archive)
```

<a id="sym-1188887"></a>

## FCompressedBufferReader::FCompressedBufferReader

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1191 · function

```
FCompressedBufferReader::FCompressedBufferReader(const FCompressedBuffer & Buffer)
```

Передаёт управление SetSource с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 1191–1194

```
1193 Вызывает SetSource(Buffer)
```

<a id="sym-1188888"></a>

## FCompressedBufferReader::ResetBuffers

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1196 · function

```
void FCompressedBufferReader::ResetBuffers()
```

AST · строки 1196–1204

```
1198 Объявляет — using namespace UE::CompressedBuffer::Private;
1199 Если (SourceArchive && Context.HeaderOffset != MAX_uint64)
1201   Вызывает SourceArchive->Seek(int64(Context.HeaderOffset))
1203 Записывает в Context значение FDecoderContext()
```

<a id="sym-1188889"></a>

## FCompressedBufferReader::ResetSource

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1206 · function

```
void FCompressedBufferReader::ResetSource()
```

AST · строки 1206–1211

```
1208 Записывает в Context.HeaderOffset значение MAX_uint64
1209 Записывает в SourceArchive значение nullptr
1210 Записывает в SourceBuffer значение nullptr
```

<a id="sym-1188890"></a>

## FCompressedBufferReader::SetSource

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1213 · function

```
void FCompressedBufferReader::SetSource(FArchive & Archive)
```

AST · строки 1213–1222

```
1215 Если (SourceArchive == &Archive)
1217   Завершает вызов без значения
1219 Записывает в Context.HeaderOffset значение MAX_uint64
1220 Записывает в SourceArchive значение &Archive
1221 Записывает в SourceBuffer значение nullptr
```

<a id="sym-1188891"></a>

## FCompressedBufferReader::SetSource

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1224 · function

```
void FCompressedBufferReader::SetSource(const FCompressedBuffer & Buffer)
```

AST · строки 1224–1233

```
1226 Если (SourceBuffer == &Buffer)
1228   Завершает вызов без значения
1230 Записывает в Context.HeaderOffset значение MAX_uint64
1231 Записывает в SourceArchive значение nullptr
1232 Записывает в SourceBuffer значение &Buffer
```

<a id="sym-1188892"></a>

## FCompressedBufferReader::GetCompressedSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1235 · function

```
uint64 FCompressedBufferReader::GetCompressedSize()
```

AST · строки 1235–1245

```
1237 Объявляет — using namespace UE::CompressedBuffer::Private;
1238 Объявляет — FHeader Header;
1239 Объявляет — FMemoryView HeaderView;
1240 Если (TryReadHeader(Header, HeaderView))
1242   Возвращает Header.TotalCompressedSize
1244 Возвращает 0
```

<a id="sym-1188893"></a>

## FCompressedBufferReader::GetRawSize

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1247 · function

```
uint64 FCompressedBufferReader::GetRawSize()
```

AST · строки 1247–1257

```
1249 Объявляет — using namespace UE::CompressedBuffer::Private;
1250 Объявляет — FHeader Header;
1251 Объявляет — FMemoryView HeaderView;
1252 Если (TryReadHeader(Header, HeaderView))
1254   Возвращает Header.TotalRawSize
1256 Возвращает 0
```

<a id="sym-1188894"></a>

## FCompressedBufferReader::GetRawHash

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1259 · function

```
FIoHash FCompressedBufferReader::GetRawHash()
```

AST · строки 1259–1269

```
1261 Объявляет — using namespace UE::CompressedBuffer::Private;
1262 Объявляет — FHeader Header;
1263 Объявляет — FMemoryView HeaderView;
1264 Если (TryReadHeader(Header, HeaderView))
1266   Возвращает Header.RawHash
1268 Возвращает FIoHash()
```

<a id="sym-1188895"></a>

## FCompressedBufferReader::TryGetCompressParameters

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1271 · function

```
bool FCompressedBufferReader::TryGetCompressParameters(ECompressedBufferCompressor & OutCompressor,ECompressedBufferCompressionLevel & OutCompressionLevel,uint64 & OutBlockSize)
```

AST · строки 1271–1284

```
1276 Объявляет — using namespace UE::CompressedBuffer::Private;
1277 Объявляет — FHeader Header;
1278 Объявляет — FMemoryView HeaderView;
1279 Если (TryReadHeader(Header, HeaderView))
1281   Возвращает Header.TryGetCompressParameters(OutCompressor, OutCompressionLevel, OutBlockSize)
1283 Возвращает false
```

<a id="sym-1188896"></a>

## FCompressedBufferReader::TryDecompressTo

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1286 · function

```
bool FCompressedBufferReader::TryDecompressTo(const FMutableMemoryView RawView,const uint64 RawOffset,ECompressedBufferDecompressFlags Flags)
```

AST · строки 1286–1310

```
1288 Объявляет — using namespace UE::CompressedBuffer::Private;
1289 Объявляет — FHeader Header;
1290 Объявляет — FMemoryView HeaderView;
1291 Если (TryReadHeader(Header, HeaderView))
1293   Объявляет — const uint64 TotalRawSize = Header.TotalRawSize;
1294   Если (RawOffset <= TotalRawSize && RawView.GetSize() <= TotalRawSize - RawOffset)
1296     Если (const FDecoder* const Decoder = GetDecoder(Header.Method))
1298       Если (Decoder->TryDecompressTo(Context, SourceArchive ? ImplicitConv<const FDecoderSource&>(FArchiveDecoderSource(*SourceArchive, Context.HeaderOffset)) : ImplicitConv<const FDecoderSource&>(FBufferDecoderSource(SourceBuffer->GetCompressed())), Header, HeaderView, RawOffset, RawView, Flags))
1304         Возвращает true
1309 Возвращает false
```

<a id="sym-1188897"></a>

## FCompressedBufferReader::Decompress

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1312 · function

```
FSharedBuffer FCompressedBufferReader::Decompress(const uint64 RawOffset,const uint64 RawSize)
```

AST · строки 1312–1338

```
1314 Объявляет — using namespace UE::CompressedBuffer::Private;
1315 Объявляет — FHeader Header;
1316 Объявляет — FMemoryView HeaderView;
1317 Если (TryReadHeader(Header, HeaderView))
1319   Объявляет — const uint64 TotalRawSize = Header.TotalRawSize;
1320   Объявляет — const uint64 RawSizeToCopy = RawSize == MAX_uint64 ? TotalRawSize - RawOffset : RawSize;
1321   Если (RawOffset <= TotalRawSize && RawSizeToCopy <= TotalRawSize - RawOffset)
1323     Если (const FDecoder* const Decoder = GetDecoder(Header.Method))
1325       Объявляет — FUniqueBuffer RawData = FUniqueBuffer::Alloc(RawSizeToCopy);
1326       Если (Decoder->TryDecompressTo(Context, SourceArchive ? ImplicitConv<const FDecoderSource&>(FArchiveDecoderSource(*SourceArchive, Context.HeaderOffset)) : ImplicitConv<const FDecoderSource&>(FBufferDecoderSource(SourceBuffer->GetCompressed())), Header, HeaderView, RawOffset, RawData, ECompressedBufferDecompressFlags::None))
1332         Возвращает RawData.MoveToShared()
1337 Возвращает FSharedBuffer()
```

<a id="sym-1188898"></a>

## FCompressedBufferReader::DecompressToComposite

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1340 · function

```
FCompositeBuffer FCompressedBufferReader::DecompressToComposite(const uint64 RawOffset,const uint64 RawSize)
```

AST · строки 1340–1362

```
1342 Объявляет — using namespace UE::CompressedBuffer::Private;
1343 Объявляет — FHeader Header;
1344 Объявляет — FMemoryView HeaderView;
1345 Если (TryReadHeader(Header, HeaderView))
1347   Объявляет — const uint64 TotalRawSize = Header.TotalRawSize;
1348   Объявляет — const uint64 RawSizeToCopy = RawSize == MAX_uint64 ? TotalRawSize - RawOffset : RawSize;
1349   Если (RawOffset <= TotalRawSize && RawSizeToCopy <= TotalRawSize - RawOffset)
1351     Если (const FDecoder* const Decoder = GetDecoder(Header.Method))
1353       Возвращает Decoder->DecompressToComposite(Context, SourceArchive ? ImplicitConv<const FDecoderSource&>(FArchiveDecoderSource(*SourceArchive, Context.HeaderOffset)) : ImplicitConv<const FDecoderSource&>(FBufferDecoderSource(SourceBuffer->GetCompressed())), Header, HeaderView, RawOffset, RawSizeToCopy)
1361 Возвращает FCompositeBuffer()
```

<a id="sym-1188899"></a>

## FCompressedBufferReader::TryReadHeader

Source/Runtime/Core/Private/Compression/CompressedBuffer.cpp, строка 1364 · function

```
bool FCompressedBufferReader::TryReadHeader(UE::CompressedBuffer::Private::FHeader & OutHeader,FMemoryView & OutHeaderView)
```

AST · строки 1364–1376

```
1366 Объявляет — using namespace UE::CompressedBuffer;
1367 Если (FArchive* const Archive = SourceArchive)
1369   Возвращает Private::TryReadHeader(Context, *Archive, OutHeader, OutHeaderView)
1371 Если (const FCompressedBuffer* const Buffer = SourceBuffer)
1373   Возвращает Private::TryReadHeader(Context, Buffer->GetCompressed(), OutHeader, OutHeaderView)
1375 Возвращает false
```

<a id="sym-1188900"></a>

## FCompressionUtil::SerializeCompressorName

Source/Runtime/Core/Private/Compression/CompressionUtil.cpp, строка 20 · function

```
void FCompressionUtil::SerializeCompressorName(FArchive & Archive,FName & Compressor)
```

AST · строки 20–95

```
22 Если ( Archive.IsLoading() )
24   Объявляет — uint8 CompressorNum;
25   Операция — Archive << CompressorNum
27   Выбор ветви — switch(CompressorNum)
29     Ветка 0
32       Объявляет — FString LoadedString;
33       Операция — Archive << LoadedString
34       Записывает в Compressor значение FName(*LoadedString)
35       Выходит из ближайшего цикла или switch — break;
37     Ветка 1
38       Записывает в Compressor значение NAME_None
39       Выходит из ближайшего цикла или switch — break;
40     Ветка 2
41       Записывает в Compressor значение NAME_Oodle
42       Выходит из ближайшего цикла или switch — break;
43     Ветка 3
44       Записывает в Compressor значение NAME_Zlib
45       Выходит из ближайшего цикла или switch — break;
46     Ветка 4
47       Записывает в Compressor значение NAME_Gzip
48       Выходит из ближайшего цикла или switch — break;
49     Ветка 5
50       Записывает в Compressor значение NAME_LZ4
51       Выходит из ближайшего цикла или switch — break;
52     Ветка default
53       Вызывает UE_LOGF(LogSerialization, Error, "SerializeCompressorName Unknown index:%d",CompressorNum )
55       Записывает в Compressor значение NAME_None
56       Выходит из ближайшего цикла или switch — break;
59 Иначе
61   Объявляет — uint8 CompressorNum = 0;
63   Если ( Compressor == NAME_None )
65     Записывает в CompressorNum значение 1
67   Иначе
67     Если ( Compressor == NAME_Oodle )
69       Записывает в CompressorNum значение 2
71     Иначе
71       Если ( Compressor == NAME_Zlib )
73         Записывает в CompressorNum значение 3
75       Иначе
75         Если ( Compressor == NAME_Gzip )
77           Записывает в CompressorNum значение 4
79         Иначе
79           Если ( Compressor == NAME_LZ4 )
81             Записывает в CompressorNum значение 5
86   Операция — Archive << CompressorNum
88   Если ( CompressorNum == 0 )
91     Объявляет — FString SavedString(Compressor.ToString());
92     Операция — Archive << SavedString
```

<a id="sym-1188901"></a>

## FCompressionUtil::HexDumpLines

Source/Runtime/Core/Private/Compression/CompressionUtil.cpp, строка 97 · function

```
TArray<FString> FCompressionUtil::HexDumpLines(const uint8 * Bytes,int64 BytesNum,int64 OffsetStart,int64 OffsetEnd,int32 BytesPerLine)
```

AST с фрагментами · строки 97–131

```
99 Объявляет — TArray<FString> Results;
101 Цикл — for (int64 Idx = OffsetStart; Idx < OffsetEnd;)
103   Объявляет — FString HexString;
104   Вызывает HexString.Reserve(128)
105   Объявляет — int64 LineOffset = OffsetStart;
106   Цикл — for (int64 Idx2 = 0; Idx2 < BytesPerLine && Idx < OffsetEnd; ++Idx, ++Idx2, ++OffsetStart)
108     Если (0 <= Idx && Idx < BytesNum)
110       Обновляет HexString операцией += с FString::Printf(TEXT("%02X "), Bytes[Idx])
112     Иначе
114       Обновляет HexString операцией += с TEXT("-- ")
116     Если ((Idx2 & 7) == 7)
118       Обновляет HexString операцией += с TEXT(" ")
121   Если (LineOffset >= 0)
123     Вызывает Results.Add(FString::Printf(TEXT("%016" INT64_X_FMT ": %s"), LineOffset, *HexString))
125   Иначе
127     Вызывает Results.Add(FString::Printf(TEXT(" -%014" INT64_X_FMT ": %s"), -LineOffset, *HexString))
130 Возвращает Results
```

<a id="sym-1188902"></a>

## FCompressionUtil::LogHexDump

Source/Runtime/Core/Private/Compression/CompressionUtil.cpp, строка 133 · function

```
void FCompressionUtil::LogHexDump(const uint8 * Bytes,int64 BytesNum,int64 OffsetStart,int64 OffsetEnd,int32 BytesPerLine)
```

AST · строки 133–143

```
135 Если (UE_LOG_ACTIVE(LogCore, Display))
137   Объявляет — TArray<FString> Results = HexDumpLines(Bytes, BytesNum, OffsetStart, OffsetEnd, BytesPerLine);
138   Перебор — for (const FString& Result : Results)
140     Вызывает UE_LOGF(LogCore, Display, "%ls", *Result)
```

<a id="sym-1188903"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(OodleDataCompression)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1188904"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 23 · prototype

```
LLM_DEFINE_TAG(OodleData)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1188905"></a>

## CreateOodleDataCompressionFormat

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 25 · prototype

```
ICompressionFormat * CreateOodleDataCompressionFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1188906"></a>

## FOodleDataCompression::ECompressorToString

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 39 · function

```
bool FOodleDataCompression::ECompressorToString(ECompressor InCompressor,const TCHAR ** OutName)
```

AST · строки 39–48

```
41 Если ((SIZE_T)InCompressor >= sizeof(CompressorNameMap) / sizeof(CompressorNameMap[0]))
43   Возвращает false
46 Записывает в *OutName значение CompressorNameMap[(uint32)InCompressor].Name
47 Возвращает true
```

<a id="sym-1188907"></a>

## FOodleDataCompression::ECompressorToString

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 50 · function

```
const TCHAR * FOodleDataCompression::ECompressorToString(ECompressor InCompressor)
```

AST · строки 50–55

```
52 Объявляет — const TCHAR* Ret = nullptr;
53 Вызывает ECompressorToString(InCompressor,&Ret)
54 Возвращает Ret
```

<a id="sym-1188908"></a>

## FOodleDataCompression::ECompressorFromString

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 57 · function

```
bool FOodleDataCompression::ECompressorFromString(const FString & InName,ECompressor & OutCompressor)
```

AST · строки 57–68

```
59 Цикл — for (SIZE_T i = 0; i < sizeof(CompressorNameMap) / sizeof(CompressorNameMap[0]); i++)
61   Если (InName == CompressorNameMap[i].Name)
63     Записывает в OutCompressor значение CompressorNameMap[i].Compressor
64     Возвращает true
67 Возвращает false
```

<a id="sym-1188909"></a>

## FOodleDataCompression::ECompressionLevelFromString

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 88 · function

```
bool FOodleDataCompression::ECompressionLevelFromString(const TCHAR * InName,ECompressionLevel & OutLevel)
```

AST · строки 88–111

```
90 Цикл — for (SIZE_T i = 0; i < sizeof(CompressionLevelNameMap) / sizeof(CompressionLevelNameMap[0]); i++)
92   Если (FCString::Stricmp(CompressionLevelNameMap[i].Name, InName) == 0)
94     Записывает в OutLevel значение CompressionLevelNameMap[i].Level
95     Возвращает true
99 Если ((InName[0] == '-' && FChar::IsDigit(InName[1])) || FChar::IsDigit(InName[0]) )
102   Объявляет — int32 PossibleCompressionLevel = FCString::Atoi(InName);
103   Если (PossibleCompressionLevel >= OodleLZ_CompressionLevel_Min && PossibleCompressionLevel <= OodleLZ_CompressionLevel_Max)
106     Записывает в OutLevel значение (ECompressionLevel)PossibleCompressionLevel
107     Возвращает true
110 Возвращает false
```

<a id="sym-1188910"></a>

## FOodleDataCompression::ECompressionLevelToString

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 113 · function

```
bool FOodleDataCompression::ECompressionLevelToString(ECompressionLevel InLevel,const TCHAR ** OutName)
```

AST · строки 113–124

```
115 Цикл — for (SIZE_T i = 0; i < sizeof(CompressionLevelNameMap) / sizeof(CompressionLevelNameMap[0]); i++)
117   Если (CompressionLevelNameMap[i].Level == InLevel)
119     Записывает в *OutName значение CompressionLevelNameMap[i].Name
120     Возвращает true
123 Возвращает false
```

<a id="sym-1188911"></a>

## FOodleDataCompression::ECompressionLevelToString

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 126 · function

```
const TCHAR * FOodleDataCompression::ECompressionLevelToString(ECompressionLevel InLevel)
```

AST · строки 126–131

```
128 Объявляет — const TCHAR* Ret = nullptr;
129 Вызывает ECompressionLevelToString(InLevel,&Ret)
130 Возвращает Ret
```

<a id="sym-1188912"></a>

## FOodleDataCompression::ECompressionLevelFromValue

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 133 · function

```
bool FOodleDataCompression::ECompressionLevelFromValue(int8 InValue,ECompressionLevel & OutLevel)
```

AST · строки 133–143

```
135 Если (InValue < OodleLZ_CompressionLevel_Min || InValue > OodleLZ_CompressionLevel_Max)
138   Возвращает false
141 Записывает в OutLevel значение (ECompressionLevel)InValue
142 Возвращает true
```

<a id="sym-1188913"></a>

## FOodleDataCompression::CompressorToOodleLZ_Compressor

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 146 · function

```
OodleLZ_Compressor FOodleDataCompression::CompressorToOodleLZ_Compressor(ECompressor Compressor)
```

AST · строки 146–164

```
148 Выбор ветви — switch(Compressor)
150   Ветка ECompressor::Selkie
151     Возвращает OodleLZ_Compressor_Selkie
152   Ветка ECompressor::Mermaid
153     Возвращает OodleLZ_Compressor_Mermaid
154   Ветка ECompressor::Kraken
155     Возвращает OodleLZ_Compressor_Kraken
156   Ветка ECompressor::Leviathan
157     Возвращает OodleLZ_Compressor_Leviathan
158   Ветка ECompressor::NotSet
159     Возвращает OodleLZ_Compressor_Invalid
160   Ветка default
161     Вызывает UE_LOGF(OodleDataCompression,Error,"Invalid Compressor: %d\n",(int)Compressor)
162     Возвращает OodleLZ_Compressor_Invalid
```

<a id="sym-1188914"></a>

## FOodleDataCompression::CompressionLevelToOodleLZ_CompressionLevel

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 166 · function

```
OodleLZ_CompressionLevel FOodleDataCompression::CompressionLevelToOodleLZ_CompressionLevel(ECompressionLevel Level)
```

AST · строки 166–177

```
168 Объявляет — int IntLevel = (int)Level;
170 Если ( IntLevel < (int)OodleLZ_CompressionLevel_Min || IntLevel > (int)OodleLZ_CompressionLevel_Max )
172   Вызывает UE_LOGF(OodleDataCompression,Error,"Invalid Level: %d\n",IntLevel)
173   Возвращает OodleLZ_CompressionLevel_Invalid
176 Возвращает (OodleLZ_CompressionLevel) IntLevel
```

<a id="sym-1188915"></a>

## FOodleDataCompression::GetCommonUsageFromLegacyCompressionFlags

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 179 · function

```
ECompressionCommonUsage FOodleDataCompression::GetCommonUsageFromLegacyCompressionFlags(ECompressionFlags Flags)
```

AST · строки 179–196

```
181 Выбор ветви — switch(Flags)
183   Ветка 0
184     Возвращает ECompressionCommonUsage::Default
185   Ветка COMPRESS_BiasSpeed
186     Возвращает ECompressionCommonUsage::FastRealtimeEncode
187   Ветка COMPRESS_BiasSize
188     Возвращает ECompressionCommonUsage::SlowerSmallerEncode
189   Ветка COMPRESS_ForPackaging
190     Возвращает ECompressionCommonUsage::SlowestOfflineDistributionEncode
192   Ветка default
193     Вызывает UE_LOGF(OodleDataCompression,Error,"Invalid ECompressionFlags : %04X\n",Flags)
194     Возвращает ECompressionCommonUsage::Default
```

<a id="sym-1188916"></a>

## FOodleDataCompression::GetCompressorAndLevelForCommonUsage

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 198 · function

```
void FOodleDataCompression::GetCompressorAndLevelForCommonUsage(ECompressionCommonUsage Usage,ECompressor & OutCompressor,ECompressionLevel & OutLevel)
```

AST · строки 198–224

```
200 Выбор ветви — switch(Usage)
202   Ветка ECompressionCommonUsage::Default
203     Записывает в OutCompressor значение ECompressor::Kraken
204     Записывает в OutLevel значение ECompressionLevel::Fast
205     Выходит из ближайшего цикла или switch — break;
206   Ветка ECompressionCommonUsage::FastRealtimeEncode
207     Записывает в OutCompressor значение ECompressor::Mermaid
208     Записывает в OutLevel значение ECompressionLevel::HyperFast2
209     Выходит из ближайшего цикла или switch — break;
210   Ветка ECompressionCommonUsage::SlowerSmallerEncode
211     Записывает в OutCompressor значение ECompressor::Kraken
212     Записывает в OutLevel значение ECompressionLevel::Normal
213     Выходит из ближайшего цикла или switch — break;
214   Ветка ECompressionCommonUsage::SlowestOfflineDistributionEncode
215     Записывает в OutCompressor значение ECompressor::Kraken
216     Записывает в OutLevel значение ECompressionLevel::Optimal2
217     Выходит из ближайшего цикла или switch — break;
218   Ветка default
219     Вызывает UE_LOGF(OodleDataCompression,Error,"Invalid ECompressionFlags : %d\n",(int)Usage)
220     Записывает в OutCompressor значение ECompressor::Selkie
221     Записывает в OutLevel значение ECompressionLevel::None
222     Завершает вызов без значения
```

<a id="sym-1188917"></a>

## FOodleDataCompression::CompressedBufferSizeNeeded

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 227 · function

```
int64 FOodleDataCompression::CompressedBufferSizeNeeded(int64 InUncompressedSize)
```

AST · строки 227–232

```
231 Возвращает OodleLZ_GetCompressedBufferSizeNeeded(OodleLZ_Compressor_Kraken, IntCastChecked<OO_SINTa>(InUncompressedSize))
```

<a id="sym-1188918"></a>

## FOodleDataCompression::GetMaximumCompressedSize

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 234 · function

```
int64 FOodleDataCompression::GetMaximumCompressedSize(int64 InUncompressedSize)
```

AST · строки 234–239

```
236 Объявляет — int64 NumBlocks = (InUncompressedSize+ OODLELZ_BLOCK_LEN-1)/OODLELZ_BLOCK_LEN;
237 Объявляет — int64 MaxCompressedSize = InUncompressedSize + NumBlocks * OODLELZ_BLOCK_MAXIMUM_EXPANSION;
238 Возвращает MaxCompressedSize
```

<a id="sym-1188919"></a>

## FOodleDataCompression::OodleScratchBuffers::OodleScratchBuffers

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 254 · function

```
FOodleDataCompression::OodleScratchBuffers::OodleScratchBuffers()
```

AST · строки 254–313

```
258 Объявляет — OO_SINTa DecoderMemorySizeNeeded = OodleLZDecoder_MemorySizeNeeded(OodleLZ_Compressor_Invalid, -1);
260 Объявляет — int32 BufferCount;
262 Если ( FPlatformProperties::RequiresCookedData() )
266   Объявляет — OO_SINTa EncoderMemorySizeNeeded = OodleLZ_GetCompressScratchMemBound(OodleLZ_Compressor_Mermaid, OodleLZ_CompressionLevel_VeryFast, 64*1024, nullptr);
268   Записывает в OodleScratchMemorySize значение DecoderMemorySizeNeeded > EncoderMemorySizeNeeded ? DecoderMemorySizeNeeded : EncoderMemorySizeNeeded
270   Записывает в BufferCount значение 2
280   Если ( GConfig )
282     Вызывает GConfig->GetInt(TEXT("OodleDataCompressionFormat"), TEXT("PreallocatedBufferCount"), BufferCount, GEngineIni)
283     Если (BufferCount < 0)
286       Записывает в BufferCount значение FPlatformMisc::NumberOfCoresIncludingHyperthreads()
290 Иначе
295   Объявляет — OO_SINTa EncoderMemorySizeNeeded = OodleLZ_GetCompressScratchMemBound(OodleLZ_Compressor_Kraken, OodleLZ_CompressionLevel_Normal, 256*1024, nullptr);
297   Записывает в OodleScratchMemorySize значение DecoderMemorySizeNeeded > EncoderMemorySizeNeeded ? DecoderMemorySizeNeeded : EncoderMemorySizeNeeded
302   Записывает в BufferCount значение FPlatformMisc::NumberOfCoresIncludingHyperthreads()
305 Записывает в OodleScratchBufferCount значение BufferCount
306 Если (OodleScratchBufferCount)
308   Вызывает LLM_SCOPE_BYTAG(OodleData)
309   Записывает в OodleScratches значение new OodleScratchBuffer[OodleScratchBufferCount]
312 Вызывает UE_LOGF(OodleDataCompression, Verbose, "OodleScratchMemorySize=%d x %d",(int)OodleScratchMemorySize,OodleScratchBufferCount)
```

<a id="sym-1188920"></a>

## FOodleDataCompression::OodleScratchBuffers::~OodleScratchBuffers

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 315 · function

```
FOodleDataCompression::OodleScratchBuffers::~OodleScratchBuffers()
```

AST · строки 315–337

```
319 Если (OodleScratchBufferCount)
321   Цикл — for (int i = 0; i < OodleScratchBufferCount; ++i)
323     Если (OodleScratches[i].OodleScratchMemoryMutex.TryLock())
325       Вызывает FMemory::Free(OodleScratches[i].OodleScratchMemory)
326       Записывает в OodleScratches[i].OodleScratchMemory значение nullptr
327       Вызывает OodleScratches[i].OodleScratchMemoryMutex.Unlock()
329     Иначе
331       Вызывает UE_LOGF(OodleDataCompression, Error, "OodleDataCompression - shutting down while in use?")
335   Операция — delete [] OodleScratches
```

<a id="sym-1188921"></a>

## FOodleDataCompression::OodleScratchBuffers::OodleDecode

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 340 · function

```
int64 FOodleDataCompression::OodleScratchBuffers::OodleDecode(const void * InCompBuf,int64 InCompBufSize64,void * OutRawBuf,int64 InRawLen64)
```

AST с фрагментами · строки 340–426

```
342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Oodle.Decode)
344 Вызывает UE_LOGF(OodleDataCompression, VeryVerbose, "OodleDecode: %lld -> %lld",InCompBufSize64,InRawLen64)
346 Объявляет — OO_SINTa InCompBufSize = IntCastChecked<OO_SINTa>(InCompBufSize64);
347 Объявляет — OO_SINTa InRawLen = IntCastChecked<OO_SINTa>(InRawLen64);
349 Если ( InCompBufSize <= 0 )
351   Вызывает UE_LOGF(OodleDataCompression, Display, "OodleDecode: no compressed buffer size to decode!")
352   Возвращает OODLELZ_FAILED
354 Иначе
354   Если ( static_cast<const OO_U8 *>(InCompBuf)[0] == 0 )
356     Вызывает UE_LOGF(OodleDataCompression, Display, "OodleDecode: compressed buffer starts with zero byte; invalid or corrupt compressed stream.")
357     Возвращает OODLELZ_FAILED
361 Цикл — for (int i = 0; i < OodleScratchBufferCount; ++i)
363   Если (OodleScratches[i].OodleScratchMemoryMutex.TryLock())
365     Если (OodleScratches[i].OodleScratchMemory == nullptr)
367       Вызывает LLM_SCOPE_BYTAG(OodleData)
369       Записывает в OodleScratches[i].OodleScratchMemory значение FMemory::Malloc(OodleScratchMemorySize)
370       Если (OodleScratches[i].OodleScratchMemory == nullptr)
372         Вызывает UE_LOG(OodleDataCompression, Error, TEXT("OodleDecode: Failed to allocate scratch buffer %" PTRINT_FMT " bytes!"), OodleScratchMemorySize)
373         Возвращает OODLELZ_FAILED
377     Объявляет — OO_SINTa Result = OodleLZ_Decompress(InCompBuf, InCompBufSize, OutRawBuf, InRawLen, OodleLZ_FuzzSafe_Yes, OodleLZ_CheckCRC_Yes, OodleLZ_Verbosity_None, NULL, 0, NULL, NULL, OodleScratches[i].OodleScratchMemory, OodleScratchMemorySize);
382     Вызывает OodleScratches[i].OodleScratchMemoryMutex.Unlock()
384     Возвращает (int64) Result
394 Объявляет — OodleLZ_Compressor CurCompressor = OodleLZ_GetChunkCompressor(InCompBuf, InCompBufSize, NULL);
395 Если ( CurCompressor == OodleLZ_Compressor_Invalid )
397   Вызывает UE_LOGF(OodleDataCompression, Display, "OodleDecode : no Oodle compressor found!; likely an invalid or corrupt compressed stream.")
398   Возвращает OODLELZ_FAILED
401 Объявляет — OO_SINTa DecoderMemorySize = OodleLZDecoder_MemorySizeNeeded(CurCompressor, InRawLen);
402 Если ( DecoderMemorySize <= 0 )
404   Вызывает UE_LOGF(OodleDataCompression, Display, "OodleDecode : MemorySizeNeeded invalid; likely an invalid or corrupt compressed stream.")
405   Возвращает OODLELZ_FAILED
408 Вызывает LLM_SCOPE_BYTAG(OodleData)
411 Объявляет — void * DecoderMemory = FMemory::Malloc(DecoderMemorySize);
412 Если (DecoderMemory == NULL)
414   Вызывает UE_LOGF(OodleDataCompression, Error, "OodleDecode - Failed to allocate %d!", (int)DecoderMemorySize)
415   Возвращает OODLELZ_FAILED
418 Объявляет — OO_SINTa Result = OodleLZ_Decompress(InCompBuf, InCompBufSize, OutRawBuf, InRawLen, OodleLZ_FuzzSafe_Yes,OodleLZ_CheckCRC_Yes,OodleLZ_Verbosity_None, NULL, 0, NULL, NULL, DecoderMemory, DecoderMemorySize);
423 Вызывает FMemory::Free(DecoderMemory)
425 Возвращает (int64) Result
```

<a id="sym-1188922"></a>

## FOodleDataCompression::OodleScratchBuffers::OodleEncode

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 429 · function

```
int64 FOodleDataCompression::OodleScratchBuffers::OodleEncode(void * OutCompressedData,int64 InCompressedBufferSize,const void * InUncompressedData,int64 InUncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks,int64 DictionaryBackup)
```

AST с фрагментами · строки 429–510

```
436 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Oodle.Encode)
438 Объявляет — OodleLZ_Compressor LZCompressor = CompressorToOodleLZ_Compressor(Compressor);
439 Объявляет — OodleLZ_CompressionLevel LZLevel = CompressionLevelToOodleLZ_CompressionLevel(Level);
441 Если ( LZCompressor == OodleLZ_Compressor_Invalid || LZLevel == OodleLZ_CompressionLevel_Invalid )
443   Вызывает UE_LOGF(OodleDataCompression,Error,"OodleEncode: Compressor or Level Invalid\n")
444   Возвращает OODLELZ_FAILED
446 Если ( InCompressedBufferSize < (int64) OodleLZ_GetCompressedBufferSizeNeeded(LZCompressor,IntCastChecked<OO_SINTa>(InUncompressedSize)) )
448   Вызывает UE_LOGF(OodleDataCompression,Error,"OodleEncode: OutCompressedSize too small\n")
449   Возвращает OODLELZ_FAILED
452 Объявляет — OodleLZ_CompressOptions LZOptions = * OodleLZ_CompressOptions_GetDefault(LZCompressor,LZLevel);
453 Если ( CompressIndependentChunks )
455   Записывает в LZOptions.seekChunkReset значение true
456   Записывает в LZOptions.seekChunkLen значение OODLELZ_BLOCK_LEN
458   Вызывает check( DictionaryBackup == 0 )
461 Объявляет — const uint8 * DictionaryStart = (const uint8 *)InUncompressedData - DictionaryBackup;
464 Цикл — for (int i = 0; i < OodleScratchBufferCount; ++i)
466   Если (OodleScratches[i].OodleScratchMemoryMutex.TryLock())
468     Если (OodleScratches[i].OodleScratchMemory == nullptr)
470       Вызывает LLM_SCOPE_BYTAG(OodleData)
472       Записывает в OodleScratches[i].OodleScratchMemory значение FMemory::Malloc(OodleScratchMemorySize)
473       Если (OodleScratches[i].OodleScratchMemory == nullptr)
475         Вызывает UE_LOG(OodleDataCompression, Error, TEXT("OodleEncode: Failed to allocate scratch buffer %" PTRINT_FMT " bytes!"), OodleScratchMemorySize)
476         Возвращает OODLELZ_FAILED
480     Объявляет — void * scratchMem = OodleScratches[i].OodleScratchMemory;
481     Объявляет — OO_SINTa scratchSize = OodleScratchMemorySize;
483     Объявляет — OO_SINTa Result = OodleLZ_Compress(LZCompressor,InUncompressedData,InUncompressedSize,OutCompressedData,LZLevel, &LZOptions,DictionaryStart,nullptr, scratchMem,scratchSize);
487     Вызывает OodleScratches[i].OodleScratchMemoryMutex.Unlock()
490     Вызывает UE_LOGF(OodleDataCompression, VeryVerbose, "OodleEncode: %ls (%ls): %lld -> %lld", \ ECompressorToString(Compressor),ECompressionLevelToString(Level),InUncompressedSize,Result)
493     Возвращает (int64) Result
499 Объявляет — void * scratchMem = nullptr;
500 Объявляет — OO_SINTa scratchSize = 0;
502 Объявляет — OO_SINTa Result = OodleLZ_Compress(LZCompressor,InUncompressedData,InUncompressedSize,OutCompressedData,LZLevel, &LZOptions,DictionaryStart,nullptr, scratchMem,scratchSize);
506 Вызывает UE_LOGF(OodleDataCompression, VeryVerbose, "OodleEncode: %ls (%ls): %lld -> %lld", \ ECompressorToString(Compressor),ECompressionLevelToString(Level),InUncompressedSize,Result)
509 Возвращает (int64) Result
```

<a id="sym-1188923"></a>

## FOodleDataCompression::GetGlobalOodleScratchBuffers

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 513 · function

```
OodleScratchBuffers * FOodleDataCompression::GetGlobalOodleScratchBuffers()
```

AST · строки 513–518

```
515 Объявляет — static OodleScratchBuffers GlobalOodleScratchBuffers;
517 Возвращает &GlobalOodleScratchBuffers
```

<a id="sym-1188924"></a>

## FOodleDataCompression::CompressionFormatInitOnFirstUseFromLock

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 523 · function

```
void FOodleDataCompression::CompressionFormatInitOnFirstUseFromLock()
```

AST · строки 523–531

```
527 Если ( GlobalOodleDataCompressionFormat != nullptr )
528   Завершает вызов без значения
530 Записывает в GlobalOodleDataCompressionFormat значение CreateOodleDataCompressionFormat()
```

<a id="sym-1188925"></a>

## FOodleDataCompression::Compress

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 534 · function

```
int64 FOodleDataCompression::Compress(void * OutCompressedData,int64 InCompressedBufferSize,const void * InUncompressedData,int64 InUncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks,int64 DictionaryBackup)
```

AST · строки 534–549

```
542 Объявляет — OodleScratchBuffers * Scratches = GetGlobalOodleScratchBuffers();
544 Объявляет — int64 EncodedSize = Scratches->OodleEncode(OutCompressedData,InCompressedBufferSize, InUncompressedData,InUncompressedSize, Compressor,Level,CompressIndependentChunks,DictionaryBackup);
548 Возвращает EncodedSize
```

<a id="sym-1188926"></a>

## FOodleDataCompression::Decompress

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 551 · function

```
bool FOodleDataCompression::Decompress(void * OutUncompressedData,int64 InUncompressedSize,const void * InCompressedData,int64 InCompressedSize)
```

AST · строки 551–566

```
555 Объявляет — OodleScratchBuffers * Scratches = GetGlobalOodleScratchBuffers();
557 Объявляет — int64 DecodeSize = Scratches->OodleDecode(InCompressedData,InCompressedSize,OutUncompressedData,InUncompressedSize);
559 Если ( DecodeSize == OODLELZ_FAILED )
561   Возвращает false
564 Вызывает check( DecodeSize == InUncompressedSize )
565 Возвращает true
```

<a id="sym-1188927"></a>

## FOodleDataCompression::OodleAlloc

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 568 · function

```
void * OODLE_CALLBACK FOodleDataCompression::OodleAlloc(OO_SINTa Size,OO_S32 Alignment)
```

AST · строки 568–572

```
570 Вызывает LLM_SCOPE_BYTAG(OodleData)
571 Возвращает FMemory::Malloc(SIZE_T(Size), uint32(Alignment))
```

<a id="sym-1188928"></a>

## FOodleDataCompression::OodleFree

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 574 · function

```
void OODLE_CALLBACK FOodleDataCompression::OodleFree(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1188929"></a>

## FOodleDataCompression::OodlePrintf

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 579 · function

```
void OODLE_CALLBACK FOodleDataCompression::OodlePrintf(int verboseLevel,const char * file,int line,const char * fmt,...)
```

AST · строки 579–589

```
581 Объявляет — TAnsiStringBuilder<256> OodleOutput;
583 Объявляет — va_list Args;
584 Вызывает va_start(Args, fmt)
585 Вызывает OodleOutput.AppendV(fmt, Args)
586 Вызывает va_end(Args)
588 Вызывает UE_LOGF(OodleDataCompression, Display, "Oodle: %s", *OodleOutput)
```

<a id="sym-1188930"></a>

## FOodleDataCompression::StartupPreInit

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 591 · function

```
void FOodleDataCompression::StartupPreInit(void)
```

AST · строки 591–608

```
597 Объявляет — OodleConfigValues OodleConfig = { };
598 Вызывает Oodle_GetConfigValues(&OodleConfig)
600 Записывает в OodleConfig.m_OodleLZ_BackwardsCompatible_MajorVersion значение 9
601 Вызывает Oodle_SetConfigValues(&OodleConfig)
606 Вызывает OodleCore_Plugins_SetAllocators(OodleAlloc, OodleFree)
607 Вызывает OodleCore_Plugins_SetPrintf(OodlePrintf)
```

<a id="sym-1188931"></a>

## FOodleDataCompression::CompressParallelSub

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 612 · function

```
int64 FOodleDataCompression::CompressParallelSub(TArray64<TArray64<uint8>> & OutChunkCompressedData,const void * InUncompressedData,int64 UncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks,int64 MinChunkSize)
```

AST · строки 612–678

```
621 Объявляет — int32 NumWorkers = 128;
622 Объявляет — int64 ChunkLen = OodleLZ_MakeSeekChunkLen(UncompressedSize,NumWorkers);
625 Если ( !CompressIndependentChunks && ChunkLen < MinChunkSize )
627   Объявляет — constexpr uint64 BlockLenMask = OODLELZ_BLOCK_LEN-1;
628   Записывает в ChunkLen значение (MinChunkSize + BlockLenMask) & (~BlockLenMask)
630 Объявляет — int64 NumChunks = (UncompressedSize + ChunkLen-1)/ChunkLen;
632 Вызывает OutChunkCompressedData.SetNum( NumChunks )
636 Объявляет — const int64 MaxDictionaryBackup = FMath::Min( 16*1024*1024 , ChunkLen );
641 Вызывает ParallelFor( TEXT("OodleCompressParallel.PF"),(int32)NumChunks,1, [&](int32 Index) { TArray64<uint8> & OutCompressedArray = OutChunkCompressedData[Index]; int64 ChunkStartPos = Index * ChunkLen; int64 ChunkUncompressedSize = FMath::Min( ChunkLen, (UncompressedSize - ChunkStartPos) ); int64 Reserve = CompressedBufferSizeNeeded(ChunkUncompressedSize); OutCompressedArray.SetNum( Reserve ); // if ! CompressIndependentChunks, do dictionary backup int64 DictionaryBackup = CompressIndependentChunks ? 0 : FMath::Min( ChunkStartPos , MaxDictionaryBackup ); const uint8 * ChunkUncompressedData = (const uint8 *)InUncompressedData + ChunkStartPos; int64 Ret = Compress(&OutCompressedArray[0],Reserve, ChunkUncompressedData,ChunkUncompressedSize, Compressor,Level,CompressIndependentChunks,DictionaryBackup); // zero size for error check( OODLELZ_FAILED == 0 ); check( Ret >= 0 ); OutCompressedArray.SetNum(Ret, EAllowShrinking::No); } , EParallelForFlags::Unbalanced )
666 Объявляет — int64 Total = 0;
667 Цикл — for(int64 i=0;i<NumChunks;i++)
669   Объявляет — int64 Len = OutChunkCompressedData[i].Num();
670   Если ( Len == 0 )
672     Возвращает OODLELZ_FAILED
674   Обновляет Total операцией += с Len
677 Возвращает Total
```

<a id="sym-1188932"></a>

## FOodleDataCompression::CompressParallelSub::__anon3b068b2b0302

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 642 · function

```
FOodleDataCompression::CompressParallelSub::__anon3b068b2b0302(int32 Index)
```

Лямбда AST · строки 642–664

```
641 Захват лямбды — [&]
643 Объявляет — TArray64<uint8> & OutCompressedArray = OutChunkCompressedData[Index];
644 Объявляет — int64 ChunkStartPos = Index * ChunkLen;
645 Объявляет — int64 ChunkUncompressedSize = FMath::Min( ChunkLen, (UncompressedSize - ChunkStartPos) );
647 Объявляет — int64 Reserve = CompressedBufferSizeNeeded(ChunkUncompressedSize);
648 Вызывает OutCompressedArray.SetNum( Reserve )
651 Объявляет — int64 DictionaryBackup = CompressIndependentChunks ? 0 : FMath::Min( ChunkStartPos , MaxDictionaryBackup );
653 Объявляет — const uint8 * ChunkUncompressedData = (const uint8 *)InUncompressedData + ChunkStartPos;
655 Объявляет — int64 Ret = Compress(&OutCompressedArray[0],Reserve, ChunkUncompressedData,ChunkUncompressedSize, Compressor,Level,CompressIndependentChunks,DictionaryBackup);
660 Вызывает check( OODLELZ_FAILED == 0 )
661 Вызывает check( Ret >= 0 )
663 Вызывает OutCompressedArray.SetNum(Ret, EAllowShrinking::No)
```

<a id="sym-1188933"></a>

## FOodleDataCompression::CompressParallel

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 680 · function

```
int64 FOodleDataCompression::CompressParallel(void * OutCompressedData,int64 CompressedBufferSize,const void * InUncompressedData,int64 UncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks,int64 MinChunkSize)
```

AST · строки 680–729

```
687 Если ( UncompressedSize <= FMath::Max(OODLELZ_BLOCK_LEN,MinChunkSize) )
689   Возвращает Compress(OutCompressedData,CompressedBufferSize, InUncompressedData,UncompressedSize,Compressor,Level,CompressIndependentChunks)
693 Объявляет — TArray64< TArray64<uint8> > Chunks;
694 Объявляет — int64 TotalCompLen = CompressParallelSub(Chunks,InUncompressedData,UncompressedSize,Compressor,Level,CompressIndependentChunks,MinChunkSize);
695 Если ( TotalCompLen <= 0 )
697   Вызывает UE_LOGF(OodleDataCompression,Error,"CompressParallelSub failed\n")
699   Возвращает TotalCompLen
702 Если ( TotalCompLen > CompressedBufferSize )
704   Вызывает UE_LOGF(OodleDataCompression,Error,"CompressParallel buffer size insufficient\n")
705   Возвращает OODLELZ_FAILED
708 Объявляет — uint8 * StartPtr = (uint8 *)OutCompressedData;
709 Объявляет — uint8 * OutPtr = StartPtr;
710 Цикл — for(int64 i=0;i<Chunks.Num();i++)
712   Вызывает memcpy(OutPtr, &Chunks[i][0] , Chunks[i].Num() )
713   Обновляет OutPtr операцией += с Chunks[i].Num()
715 Вызывает check( (OutPtr - StartPtr) == TotalCompLen )
717 Ветка препроцессора — #if 0
720   Объявляет — TArray64<uint8> Decomp;
721   Вызывает Decomp.SetNum(UncompressedSize)
722   Вызывает DecompressParallel(&Decomp[0],Decomp.Num(),OutCompressedData,TotalCompLen)
724   Вызывает check( memcmp(InUncompressedData,&Decomp[0],UncompressedSize) == 0 )
728 Возвращает TotalCompLen
```

<a id="sym-1188934"></a>

## FOodleDataCompression::CompressParallel

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 731 · function

```
int64 FOodleDataCompression::CompressParallel(TArray64<uint8> & OutCompressedArray,const void * InUncompressedData,int64 UncompressedSize,ECompressor Compressor,ECompressionLevel Level,bool CompressIndependentChunks,int64 MinChunkSize)
```

AST · строки 731–780

```
739 Объявляет — int64 StartNum = OutCompressedArray.Num();
741 Если ( UncompressedSize <= FMath::Max(OODLELZ_BLOCK_LEN,MinChunkSize) )
743   Объявляет — int64 Reserve = CompressedBufferSizeNeeded(UncompressedSize);
744   Вызывает OutCompressedArray.SetNum( StartNum + Reserve )
746   Объявляет — int64 TotalCompLen = Compress(&OutCompressedArray[StartNum],Reserve, InUncompressedData,UncompressedSize,Compressor,Level,CompressIndependentChunks);
749   Если ( TotalCompLen <= 0 )
751     Возвращает TotalCompLen
754   Вызывает check( TotalCompLen <= Reserve )
755   Вызывает OutCompressedArray.SetNum( StartNum + TotalCompLen , EAllowShrinking::No)
756   Возвращает TotalCompLen
759 Объявляет — TArray64< TArray64<uint8> > Chunks;
760 Объявляет — int64 TotalCompLen = CompressParallelSub(Chunks,InUncompressedData,UncompressedSize,Compressor,Level,CompressIndependentChunks,MinChunkSize);
761 Если ( TotalCompLen <= 0 )
763   Вызывает UE_LOGF(OodleDataCompression,Error,"CompressParallelSub failed\n")
765   Возвращает TotalCompLen
768 Вызывает OutCompressedArray.SetNum( StartNum + TotalCompLen )
770 Объявляет — uint8 * StartPtr = &OutCompressedArray[StartNum];
771 Объявляет — uint8 * OutPtr = StartPtr;
772 Цикл — for(int64 i=0;i<Chunks.Num();i++)
774   Вызывает memcpy(OutPtr, &Chunks[i][0] , Chunks[i].Num() )
775   Обновляет OutPtr операцией += с Chunks[i].Num()
777 Вызывает check( (OutPtr - StartPtr) == TotalCompLen )
779 Возвращает TotalCompLen
```

<a id="sym-1188935"></a>

## FOodleDataCompression::DecompressParallel

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 782 · function

```
bool FOodleDataCompression::DecompressParallel(void * OutUncompressedData,int64 UncompressedSize,const void * InCompressedData,int64 CompressedSize)
```

AST · строки 782–853

```
787 Если ( UncompressedSize <= 2*OODLELZ_BLOCK_LEN )
791   Возвращает Decompress(OutUncompressedData,UncompressedSize,InCompressedData,CompressedSize)
803 Объявляет — int32 NumWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
804 Объявляет — int32 ChunkLen = OodleLZ_MakeSeekChunkLen(UncompressedSize,NumWorkers*3);
805 Объявляет — int64 NumChunks = (UncompressedSize + ChunkLen-1)/ChunkLen;
807 Объявляет — int64 SeekTableMemSize = OodleLZ_GetSeekTableMemorySizeNeeded((int32)NumChunks,OodleLZSeekTable_Flags_None);
808 Объявляет — void * SeekTableMem = FMemory::Malloc(SeekTableMemSize);
809 Объявляет — OodleLZ_SeekTable * SeekTable = (OodleLZ_SeekTable *) SeekTableMem;
811 Если ( ! OodleLZ_FillSeekTable(SeekTable,OodleLZSeekTable_Flags_None,ChunkLen,OutUncompressedData,UncompressedSize,InCompressedData,CompressedSize) )
813   Вызывает UE_LOGF(OodleDataCompression,Display,"OodleLZ_FillSeekTable failed\n")
814   Возвращает false
817 Если ( ! SeekTable->seekChunksIndependent )
821   Вызывает FMemory::Free(SeekTableMem)
823   Возвращает Decompress(OutUncompressedData,UncompressedSize,InCompressedData,CompressedSize)
826 Объявляет — TArray64<int64> SeekCompressedPos;
827 Вызывает SeekCompressedPos.SetNum(NumChunks+1)
828 Записывает в SeekCompressedPos[0] значение 0
829 Цикл — for(int64 i=0;i<NumChunks;i++)
831   Записывает в SeekCompressedPos[i+1] значение SeekCompressedPos[i] + SeekTable->seekChunkCompLens[i]
834 Объявляет — bool AnyFailed = false;
836 Вызывает ParallelFor( TEXT("OodleDecompressParallel.PF"),(int32)NumChunks,1, [&](int32 Index) { int64 RawPos = Index * ChunkLen; int64 RawLen = FMath::Min( ChunkLen, (UncompressedSize - RawPos) ); int64 CompPos = SeekCompressedPos[Index]; int64 CompLen = SeekTable->seekChunkCompLens[Index]; if ( ! Decompress( (uint8 *)OutUncompressedData + RawPos,RawLen,(const uint8 *)InCompressedData + CompPos,CompLen) ) { // no need for atomics : AnyFailed = true; } }, EParallelForFlags::Unbalanced )
850 Вызывает FMemory::Free(SeekTableMem)
852 Возвращает !AnyFailed
```

<a id="sym-1188936"></a>

## FOodleDataCompression::DecompressParallel::__anon3b068b2b0402

Source/Runtime/Core/Private/Compression/OodleDataCompression.cpp, строка 837 · function

```
FOodleDataCompression::DecompressParallel::__anon3b068b2b0402(int32 Index)
```

Лямбда AST · строки 837–848

```
836 Захват лямбды — [&]
838 Объявляет — int64 RawPos = Index * ChunkLen;
839 Объявляет — int64 RawLen = FMath::Min( ChunkLen, (UncompressedSize - RawPos) );
840 Объявляет — int64 CompPos = SeekCompressedPos[Index];
841 Объявляет — int64 CompLen = SeekTable->seekChunkCompLens[Index];
843 Если ( ! Decompress( (uint8 *)OutUncompressedData + RawPos,RawLen,(const uint8 *)InCompressedData + CompPos,CompLen) )
846   Записывает в AnyFailed значение true
```

<a id="sym-1188937"></a>

## FOodleDataCompressionFormat::OodleAlloc

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 113 · function

```
void * FOodleDataCompressionFormat::OodleAlloc(OO_SINTa Size,OO_S32 Alignment)
```

AST · строки 113–116

```
115 Возвращает FMemory::Malloc(SIZE_T(Size), uint32(Alignment))
```

<a id="sym-1188938"></a>

## FOodleDataCompressionFormat::OodleFree

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 118 · function

```
void FOodleDataCompressionFormat::OodleFree(void * Ptr)
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1188939"></a>

## FOodleDataCompressionFormat::FOodleDataCompressionFormat

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 123 · function

```
FOodleDataCompressionFormat::FOodleDataCompressionFormat(OodleLZ_Compressor InCompressor,OodleLZ_CompressionLevel InCompressionLevel,int InSpaceSpeedTradeoffBytes,void * InOodleCompressFuncPtr,void * InOodleSetAllocatorsFuncPtr)
```

AST · строки 123–137

```
125 Записывает в Compressor значение InCompressor
126 Записывает в CompressionLevel значение InCompressionLevel
127 Записывает в CompressionOptions значение *OodleLZ_CompressOptions_GetDefault(Compressor, CompressionLevel)
128 Записывает в CompressionOptions.spaceSpeedTradeoffBytes значение InSpaceSpeedTradeoffBytes
130 Записывает в CompressionOptions.makeLongRangeMatcher значение false
132 Записывает в OodleLZCompressFuncPtr значение (t_fp_OodleLZ_Compress *) InOodleCompressFuncPtr
133 Если (InOodleSetAllocatorsFuncPtr)
135   Вызывает ((t_fp_OodleSetAllocators *)(InOodleSetAllocatorsFuncPtr))(OodleAlloc, OodleFree)
```

<a id="sym-1188940"></a>

## FOodleDataCompressionFormat::~FOodleDataCompressionFormat

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 139 · function

```
FOodleDataCompressionFormat::~FOodleDataCompressionFormat()
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-1188941"></a>

## FOodleDataCompressionFormat::GetCompressorString

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 143 · function

```
FString FOodleDataCompressionFormat::GetCompressorString() const
```

AST · строки 143–156

```
146 Выбор ветви — switch (Compressor)
148   Ветка OodleLZ_Compressor_Selkie
148     Возвращает TEXT("Selkie")
149   Ветка OodleLZ_Compressor_Mermaid
149     Возвращает TEXT("Mermaid")
150   Ветка OodleLZ_Compressor_Kraken
150     Возвращает TEXT("Kraken")
151   Ветка OodleLZ_Compressor_Leviathan
151     Возвращает TEXT("Leviathan")
152   Ветка OodleLZ_Compressor_Hydra
152     Возвращает TEXT("Hydra")
153   Ветка default
153     Выходит из ближайшего цикла или switch — break;
155 Возвращает TEXT("Unknown")
```

<a id="sym-1188942"></a>

## FOodleDataCompressionFormat::GetCompressionLevelString

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 158 · function

```
FString FOodleDataCompressionFormat::GetCompressionLevelString() const
```

AST · строки 158–179

```
160 Выбор ветви — switch (CompressionLevel)
162   Ветка OodleLZ_CompressionLevel_HyperFast4
162     Возвращает TEXT("HyperFast4")
163   Ветка OodleLZ_CompressionLevel_HyperFast3
163     Возвращает TEXT("HyperFast3")
164   Ветка OodleLZ_CompressionLevel_HyperFast2
164     Возвращает TEXT("HyperFast2")
165   Ветка OodleLZ_CompressionLevel_HyperFast1
165     Возвращает TEXT("HyperFast1")
166   Ветка OodleLZ_CompressionLevel_None
166     Возвращает TEXT("None")
167   Ветка OodleLZ_CompressionLevel_SuperFast
167     Возвращает TEXT("SuperFast")
168   Ветка OodleLZ_CompressionLevel_VeryFast
168     Возвращает TEXT("VeryFast")
169   Ветка OodleLZ_CompressionLevel_Fast
169     Возвращает TEXT("Fast")
170   Ветка OodleLZ_CompressionLevel_Normal
170     Возвращает TEXT("Normal")
171   Ветка OodleLZ_CompressionLevel_Optimal1
171     Возвращает TEXT("Optimal1")
172   Ветка OodleLZ_CompressionLevel_Optimal2
172     Возвращает TEXT("Optimal2")
173   Ветка OodleLZ_CompressionLevel_Optimal3
173     Возвращает TEXT("Optimal3")
174   Ветка OodleLZ_CompressionLevel_Optimal4
174     Возвращает TEXT("Optimal4")
175   Ветка OodleLZ_CompressionLevel_Optimal5
175     Возвращает TEXT("Optimal5")
176   Ветка default
176     Выходит из ближайшего цикла или switch — break;
178 Возвращает TEXT("Unknown")
```

<a id="sym-1188943"></a>

## FOodleDataCompressionFormat::DoesOwnWorthDecompressingCheck

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 181 · function

```
bool FOodleDataCompressionFormat::DoesOwnWorthDecompressingCheck()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–185

```
184 Возвращает true
```

<a id="sym-1188944"></a>

## FOodleDataCompressionFormat::GetCompressionFormatName

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 187 · function

```
FName FOodleDataCompressionFormat::GetCompressionFormatName()
```

AST · строки 187–190

```
189 Возвращает NAME_Oodle
```

<a id="sym-1188945"></a>

## FOodleDataCompressionFormat::GetVersion

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 192 · function

```
uint32 FOodleDataCompressionFormat::GetVersion()
```

AST · строки 192–195

```
194 Возвращает 20000 + OODLE2_VERSION_MAJOR*100 + OODLE2_VERSION_MINOR
```

<a id="sym-1188946"></a>

## FOodleDataCompressionFormat::GetDDCKeySuffix

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 198 · function

```
FString FOodleDataCompressionFormat::GetDDCKeySuffix()
```

AST · строки 198–203

```
202 Возвращает FString::Printf(TEXT("C_%s_CL_%s_%s"), *GetCompressorString(), *GetCompressionLevelString(), OODLE_DERIVEDDATA_VER)
```

<a id="sym-1188947"></a>

## FOodleDataCompressionFormat::Compress

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 205 · function

```
bool FOodleDataCompressionFormat::Compress(void * OutCompressedBuffer,int64 & OutCompressedSize,const void * InUncompressedBuffer,int64 InUncompressedSize,uintptr_t InCompressionData,ECompressionFlags Flags)
```

AST · строки 205–304

```
208 Объявляет — int64 CompressedBufferSize = OutCompressedSize;
211 Объявляет — int64 CheckCompressedBufferSize;
212 Если (!GetCompressedBufferSize(CheckCompressedBufferSize, InUncompressedSize, InCompressionData))
214   Возвращает false
216 Вызывает checkf(CompressedBufferSize >= CheckCompressedBufferSize, TEXT("The compressed buffer size (%lld) must be larger than %lld"), CompressedBufferSize, CheckCompressedBufferSize)
218 Если ( Flags & COMPRESS_ForPackaging )
223   Объявляет — OO_SINTa Result = 0;
225   Если ( OodleLZCompressFuncPtr != nullptr )
228     Записывает в Result значение (*OodleLZCompressFuncPtr)(Compressor, InUncompressedBuffer, InUncompressedSize, OutCompressedBuffer, CompressionLevel, NULL, NULL, NULL)
235     Ветка препроцессора — #if 0 // DO_CHECK
236       Если ( Result > 0 )
240         Объявляет — int64 DecodeSpaceSize = InUncompressedSize + 16;
241         Объявляет — void * DecodeSpace = FMemory::Malloc(DecodeSpaceSize);
242         Вызывает check( DecodeSpace != nullptr )
244         Объявляет — OO_SINTa DecRet = OodleLZ_Decompress(OutCompressedBuffer,Result,DecodeSpace,InUncompressedSize,OodleLZ_FuzzSafe_Yes);
245         Вызывает check( DecRet == InUncompressedSize )
247         Объявляет — int cmp = memcmp(DecodeSpace,InUncompressedBuffer,InUncompressedSize);
248         Вызывает check( cmp == 0 )
250         Вызывает FMemory::Free(DecodeSpace)
254   Иначе
256     Записывает в Result значение OodleLZ_Compress(Compressor, InUncompressedBuffer, InUncompressedSize, OutCompressedBuffer, CompressionLevel, &CompressionOptions)
262   Если (Result <= 0)
264     Записывает в OutCompressedSize значение -1
265     Возвращает false
267   Иначе
269     Записывает в OutCompressedSize значение Result
270     Возвращает true
273 Иначе
282   Объявляет — FOodleDataCompression::ECompressor CurCompressor;
283   Объявляет — FOodleDataCompression::ECompressionLevel CurCompressionLevel;
284   Объявляет — FOodleDataCompression::ECompressionCommonUsage Usage = FOodleDataCompression::GetCommonUsageFromLegacyCompressionFlags(Flags);
285   Вызывает GetCompressorAndLevelForCommonUsage(Usage,CurCompressor,CurCompressionLevel)
287   Объявляет — int64 Result = FOodleDataCompression::Compress( OutCompressedBuffer,CompressedBufferSize, InUncompressedBuffer,InUncompressedSize, CurCompressor,CurCompressionLevel);
292   Если ( Result <= 0 )
294     Записывает в OutCompressedSize значение -1
295     Возвращает false
297   Иначе
299     Записывает в OutCompressedSize значение Result
300     Возвращает true
```

<a id="sym-1188948"></a>

## FOodleDataCompressionFormat::Uncompress

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 306 · function

```
bool FOodleDataCompressionFormat::Uncompress(void * OutUncompressedBuffer,int64 UncompressedSize,const void * InCompressedBuffer,int64 InCompressedSize,uintptr_t CompressionData)
```

Возвращает результат FOodleDataCompression::Decompress с аргументами  OutUncompressedBuffer, UncompressedSize, InCompressedBuffer,InCompressedSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–311

```
308 Возвращает FOodleDataCompression::Decompress( OutUncompressedBuffer, UncompressedSize, InCompressedBuffer,InCompressedSize)
```

<a id="sym-1188949"></a>

## FOodleDataCompressionFormat::GetCompressedBufferSize

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 313 · function

```
bool FOodleDataCompressionFormat::GetCompressedBufferSize(int64 & OutBufferNeeded,int64 UncompressedSize,uintptr_t CompressionData)
```

AST · строки 313–334

```
316 Объявляет — int64 Needed = OodleLZ_GetCompressedBufferSizeNeeded(Compressor, UncompressedSize);
318 Если ( OodleLZCompressFuncPtr != nullptr )
323   Объявляет — int64 NumSeekChunks = (UncompressedSize + OODLELZ_BLOCK_LEN-1)/OODLELZ_BLOCK_LEN;
325   Обновляет Needed операцией += с 274*NumSeekChunks
332 Записывает в OutBufferNeeded значение Needed
333 Возвращает true
```

<a id="sym-1188950"></a>

## CreateOodleDataCompressionFormat

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 337 · prototype

```
ICompressionFormat * CreateOodleDataCompressionFormat()
```

[Разбор связанной реализации](symbols-1189.md#sym-1188951)

<a id="sym-1188951"></a>

## CreateOodleDataCompressionFormat

Source/Runtime/Core/Private/Compression/OodleDataCompressionFormat.cpp, строка 339 · function

```
ICompressionFormat * CreateOodleDataCompressionFormat()
```

AST · строки 339–521

```
347 Объявляет — OodleLZ_Compressor UsedCompressor = OodleLZ_Compressor_Mermaid;
348 Объявляет — OodleLZ_CompressionLevel UsedLevel = OodleLZ_CompressionLevel_VeryFast;
349 Объявляет — int32 SpaceSpeedTradeoff = OODLELZ_SPACESPEEDTRADEOFFBYTES_DEFAULT;
350 Объявляет — void * OodleCompressFuncPtr = nullptr;
351 Объявляет — void * OodleSetAllocatorsFuncPtr = nullptr;
353 Ветка препроцессора — #if ( (!UE_BUILD_SHIPPING) || WITH_EDITOR )
366   Объявляет — bool IsProgram = IS_PROGRAM;
367   Объявляет — bool IsIOStore = FCString::Strifind(FCommandLine::Get(), TEXT("-run=iostore")) != NULL;
371   Если ( IsProgram || IsIOStore )
374     Записывает в UsedCompressor значение OodleLZ_Compressor_Kraken
377     Записывает в UsedLevel значение OodleLZ_CompressionLevel_Normal
380     Записывает в SpaceSpeedTradeoff значение OODLELZ_SPACESPEEDTRADEOFFBYTES_DEFAULT
385     Объявляет — TMap<FString, OodleLZ_Compressor> MethodMap = { { TEXT("Selkie"), OodleLZ_Compressor_Selkie }, { TEXT("Mermaid"), OodleLZ_Compressor_Mermaid }, { TEXT("Kraken"), OodleLZ_Compressor_Kraken }, { TEXT("Leviathan"), OodleLZ_Compressor_Leviathan }, { TEXT("Hydra"), OodleLZ_Compressor_Hydra }, // when adding here remember to update FOodleDataCompressionFormat::GetCompressorString() };
394     Объявляет — TMap<FString, OodleLZ_CompressionLevel> LevelMap = { { TEXT("HyperFast4"), OodleLZ_CompressionLevel_HyperFast4 }, { TEXT("HyperFast3"), OodleLZ_CompressionLevel_HyperFast3 }, { TEXT("HyperFast2"), OodleLZ_CompressionLevel_HyperFast2 }, { TEXT("HyperFast1"), OodleLZ_CompressionLevel_HyperFast1 }, { TEXT("HyperFast"), OodleLZ_CompressionLevel_HyperFast1 }, { TEXT("None") , OodleLZ_CompressionLevel_None }, { TEXT("SuperFast"), OodleLZ_CompressionLevel_SuperFast }, { TEXT("VeryFast"), OodleLZ_CompressionLevel_VeryFast }, { TEXT("Fast") , OodleLZ_CompressionLevel_Fast }, { TEXT("Normal"), OodleLZ_CompressionLevel_Normal }, { TEXT("Optimal1"), OodleLZ_CompressionLevel_Optimal1 }, { TEXT("Optimal2"), OodleLZ_CompressionLevel_Optimal2 }, { TEXT("Optimal") , OodleLZ_CompressionLevel_Optimal2 }, { TEXT("Optimal3"), OodleLZ_CompressionLevel_Optimal3 }, { TEXT("Optimal4"), OodleLZ_CompressionLevel_Optimal4 }, { TEXT("Optimal5"), OodleLZ_CompressionLevel_Optimal5 }, { TEXT("-4"), OodleLZ_CompressionLevel_HyperFast4 }, { TEXT("-3"), OodleLZ_CompressionLevel_HyperFast3 }, { TEXT("-2"), OodleLZ_CompressionLevel_HyperFast2 }, { TEXT("-1"), OodleLZ_CompressionLevel_HyperFast1 }, { TEXT("0"), OodleLZ_CompressionLevel_None }, { TEXT("1"), OodleLZ_CompressionLevel_SuperFast }, { TEXT("2"), OodleLZ_CompressionLevel_VeryFast }, { TEXT("3"), OodleLZ_CompressionLevel_Fast }, { TEXT("4"), OodleLZ_CompressionLevel_Normal }, { TEXT("5"), OodleLZ_CompressionLevel_Optimal1 }, { TEXT("6"), OodleLZ_CompressionLevel_Optimal2 }, { TEXT("7"), OodleLZ_CompressionLevel_Optimal3 }, { TEXT("8"), OodleLZ_CompressionLevel_Optimal4 }, { TEXT("9"), OodleLZ_CompressionLevel_Optimal5 }, // when adding here remember to update FOodleDataCompressionFormat::GetCompressionLevelString() };
431     Объявляет — FString Method;
432     Объявляет — FString Level;
436     Вызывает FParse::Value(FCommandLine::Get(), TEXT("compressmethod="), Method)
437     Вызывает FParse::Value(FCommandLine::Get(), TEXT("compresslevel="), Level)
438     Вызывает FParse::Value(FCommandLine::Get(), TEXT("OodleSpaceSpeedTradeoff="), SpaceSpeedTradeoff)
440     Объявляет — OodleLZ_Compressor * pUsedCompressor = MethodMap.Find(Method);
441     Если (pUsedCompressor)
443       Записывает в UsedCompressor значение *pUsedCompressor
446     Объявляет — OodleLZ_CompressionLevel * pUsedLevel = LevelMap.Find(Level);
447     Если (pUsedLevel)
449       Записывает в UsedLevel значение *pUsedLevel
453     Объявляет — bool bUseCompressionFormatOodle = ( FCString::Strifind(FCommandLine::Get(), TEXT("-compressionformats=oodle")) != NULL ) || ( FCString::Strifind(FCommandLine::Get(), TEXT("-compressionformat=oodle")) != NULL );
457     Если ( bUseCompressionFormatOodle )
459       Вызывает UE_LOGF(OodleDataCompression, Display, "Oodle v%ls format for pak/iostore with method=%ls, level=%d=%ls", TEXT(OodleVersion), **MethodMap.FindKey(UsedCompressor), (int)UsedLevel, **LevelMap.FindKey(UsedLevel) )
467       Объявляет — FString OodleDLL;
470       Вызывает FParse::Value(FCommandLine::Get(), TEXT("OodleCompressDLL="), OodleDLL)
472       Если ( OodleDLL.Equals( TEXT("latest"), ESearchCase::IgnoreCase) )
475         Записывает в OodleDLL значение TEXT("")
478       Если ( ! OodleDLL.IsEmpty() )
480         Вызывает UE_LOGF(OodleDataCompression, Display, "OodleCompressDLL=%ls", *OodleDLL)
485         Объявляет — void * OodleDLLHandle = FPlatformProcess::GetDllHandle(*OodleDLL);
487         Если ( OodleDLLHandle == nullptr )
489           Вызывает UE_LOGF(OodleDataCompression, Warning, "OodleCompressDLL %ls requested but could not be loaded", *OodleDLL)
491         Иначе
494           Записывает в OodleCompressFuncPtr значение FPlatformProcess::GetDllExport( OodleDLLHandle, TEXT("OodleLZ_Compress") )
495           Если ( OodleCompressFuncPtr == nullptr )
497             Вызывает UE_LOGF(OodleDataCompression, Warning, "OodleCompressDLL %ls loaded but no OodleLZ_Compress !?", *OodleDLL)
499           Записывает в OodleSetAllocatorsFuncPtr значение FPlatformProcess::GetDllExport( OodleDLLHandle, TEXT("OodlePlugins_SetAllocators") )
514 Объявляет — ICompressionFormat * CompressionFormat = new FOodleDataCompressionFormat(UsedCompressor, UsedLevel, SpaceSpeedTradeoff, OodleCompressFuncPtr, OodleSetAllocatorsFuncPtr);
516 Вызывает IModularFeatures::Get().RegisterModularFeature(COMPRESSION_FORMAT_FEATURE_NAME, CompressionFormat)
520 Возвращает CompressionFormat
```

<a id="sym-1188952"></a>

## FOodleCompressedArray::CompressData

Source/Runtime/Core/Private/Compression/OodleDataCompressionUtil.cpp, строка 10 · function

```
bool FOodleCompressedArray::CompressData(TArray<uint8> & OutCompressed,const void * InData,int32 InDataSize,FOodleDataCompression::ECompressor InCompressor,FOodleDataCompression::ECompressionLevel InLevel)
```

AST · строки 10–47

```
12 Если (InDataSize < 0 || InData == nullptr)
14   Возвращает false
18 Объявляет — int32 HeaderSizeNeeded = sizeof(int32) * 2;
21 Объявляет — int32 CompSizeNeeded = IntCastChecked<int32>(FOodleDataCompression::CompressedBufferSizeNeeded(InDataSize));
22 Вызывает OutCompressed.SetNum( IntCastChecked<int32>( HeaderSizeNeeded + CompSizeNeeded) )
25 Объявляет — void* CompPtr = OutCompressed.GetData() + HeaderSizeNeeded;
26 Объявляет — int32 CompressedSize = IntCastChecked<int32>(FOodleDataCompression::CompressParallel(CompPtr, CompSizeNeeded, InData, InDataSize, InCompressor, InLevel));
27 Если ( CompressedSize <= 0 )
30   Вызывает OutCompressed.Empty()
31   Возвращает false
34 Объявляет — int32* Sizes = (int32*)OutCompressed.GetData();
36 Записывает в Sizes[0] значение InDataSize
37 Записывает в Sizes[1] значение CompressedSize
39 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
40   Записывает в Sizes[0] значение BYTESWAP_ORDER32(Sizes[0])
41   Записывает в Sizes[1] значение BYTESWAP_ORDER32(Sizes[1])
45 Вызывает OutCompressed.SetNum( IntCastChecked<int32>(CompressedSize + HeaderSizeNeeded) , EAllowShrinking::No)
46 Возвращает true
```

<a id="sym-1188953"></a>

## FOodleCompressedArray::CompressData64

Source/Runtime/Core/Private/Compression/OodleDataCompressionUtil.cpp, строка 48 · function

```
bool FOodleCompressedArray::CompressData64(TArray64<uint8> & OutCompressed,const void * InData,int64 InDataSize,FOodleDataCompression::ECompressor InCompressor,FOodleDataCompression::ECompressionLevel InLevel)
```

AST · строки 48–110

```
50 Если (InDataSize < 0 || InData == nullptr)
52   Возвращает false
56 Объявляет — int32 HeaderSizeNeeded = sizeof(int32) * 2;
57 Если (InDataSize >= (1U << 31))
59   Записывает в HeaderSizeNeeded значение sizeof(int64) * 2
63 Объявляет — int64 WorkingSizeNeeded = FOodleDataCompression::CompressedBufferSizeNeeded(InDataSize);
64 Вызывает OutCompressed.SetNum(HeaderSizeNeeded + WorkingSizeNeeded)
67 Объявляет — void* CompPtr = OutCompressed.GetData() + HeaderSizeNeeded;
68 Объявляет — int64 CompressedSize = FOodleDataCompression::CompressParallel(CompPtr, WorkingSizeNeeded, InData, InDataSize, InCompressor, InLevel);
69 Если (CompressedSize <= 0)
72   Вызывает OutCompressed.Empty()
73   Возвращает false
76 Если (HeaderSizeNeeded == sizeof(int64)*2)
78   Объявляет — uint64* Sizes = (uint64*)OutCompressed.GetData();
80   Записывает в Sizes[0] значение (uint64)InDataSize | (1ULL << 63)
81   Записывает в Sizes[1] значение (uint64)CompressedSize
83   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
84     Записывает в Sizes[0] значение BYTESWAP_ORDER64(Sizes[0])
85     Записывает в Sizes[1] значение BYTESWAP_ORDER64(Sizes[1])
88 Иначе
93   Вызывает check(CompressedSize < (1U << 31))
96   Объявляет — int32* Sizes = (int32*)OutCompressed.GetData();
98   Записывает в Sizes[0] значение (int32)InDataSize
99   Записывает в Sizes[1] значение (int32)CompressedSize
101   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
102     Записывает в Sizes[0] значение BYTESWAP_ORDER32(Sizes[0])
103     Записывает в Sizes[1] значение BYTESWAP_ORDER32(Sizes[1])
108 Вызывает OutCompressed.SetNum(CompressedSize + HeaderSizeNeeded, EAllowShrinking::No)
109 Возвращает true
```

<a id="sym-1188954"></a>

## FOodleCompressedArray::DecompressToExistingBuffer

Source/Runtime/Core/Private/Compression/OodleDataCompressionUtil.cpp, строка 112 · function

```
bool FOodleCompressedArray::DecompressToExistingBuffer(void * InDestinationBuffer,int64 InDestinationBufferSize,TArray<uint8> const & InCompressed)
```

AST · строки 112–133

```
114 Объявляет — int32 DecompressedSize, CompressedSize;
115 Объявляет — int32 OffsetToCompressedData = PeekSizes(InCompressed, CompressedSize, DecompressedSize);
116 Если (OffsetToCompressedData == 0)
118   Возвращает false
121 Если ( DecompressedSize > InDestinationBufferSize )
123   Возвращает false
127 Если ( OffsetToCompressedData + CompressedSize > InCompressed.Num() )
129   Возвращает false
132 Возвращает FOodleDataCompression::DecompressParallel(InDestinationBuffer, DecompressedSize, InCompressed.GetData() + OffsetToCompressedData, CompressedSize)
```

<a id="sym-1188955"></a>

## FOodleCompressedArray::DecompressToExistingBuffer64

Source/Runtime/Core/Private/Compression/OodleDataCompressionUtil.cpp, строка 134 · function

```
bool FOodleCompressedArray::DecompressToExistingBuffer64(void * InDestinationBuffer,int64 InDestinationBufferSize,TArray64<uint8> const & InCompressed)
```

AST · строки 134–155

```
136 Объявляет — int64 DecompressedSize, CompressedSize;
137 Объявляет — int32 OffsetToCompressedData = PeekSizes64(InCompressed, CompressedSize, DecompressedSize);
138 Если (OffsetToCompressedData == 0)
140   Возвращает false
143 Если ( DecompressedSize > InDestinationBufferSize )
145   Возвращает false
149 Если ( OffsetToCompressedData + CompressedSize > InCompressed.Num() )
151   Возвращает false
154 Возвращает FOodleDataCompression::DecompressParallel(InDestinationBuffer, DecompressedSize, InCompressed.GetData() + OffsetToCompressedData, CompressedSize)
```

<a id="sym-1188956"></a>

## FOodleCompressedArray::DecompressToAllocatedBuffer

Source/Runtime/Core/Private/Compression/OodleDataCompressionUtil.cpp, строка 157 · function

```
bool FOodleCompressedArray::DecompressToAllocatedBuffer(void * & OutDestinationBuffer,int32 & OutDestinationBufferSize,TArray<uint8> const & InCompressed)
```

AST · строки 157–186

```
159 Объявляет — int32 DecompressedSize, CompressedSize;
160 Объявляет — int32 OffsetToCompressedData = PeekSizes(InCompressed, CompressedSize, DecompressedSize);
161 Если (OffsetToCompressedData == 0)
163   Возвращает false
167 Вызывает check(OffsetToCompressedData + CompressedSize <= InCompressed.Num())
169 Объявляет — void* DestinationBuffer = FMemory::Malloc(DecompressedSize);
170 Если (DestinationBuffer == 0)
172   Возвращает false
175 Записывает в OutDestinationBufferSize значение DecompressedSize
176 Записывает в OutDestinationBuffer значение DestinationBuffer
178 Если (FOodleDataCompression::DecompressParallel(DestinationBuffer, DecompressedSize, InCompressed.GetData() + OffsetToCompressedData, CompressedSize) == false)
180   Вызывает FMemory::Free(DestinationBuffer)
181   Записывает в OutDestinationBuffer значение 0
182   Возвращает false
185 Возвращает true
```

<a id="sym-1188957"></a>

## FOodleCompressedArray::DecompressToAllocatedBuffer64

Source/Runtime/Core/Private/Compression/OodleDataCompressionUtil.cpp, строка 187 · function

```
bool FOodleCompressedArray::DecompressToAllocatedBuffer64(void * & OutDestinationBuffer,int64 & OutDestinationBufferSize,TArray64<uint8> const & InCompressed)
```

AST · строки 187–216

```
189 Объявляет — int64 DecompressedSize, CompressedSize;
190 Объявляет — int32 OffsetToCompressedData = PeekSizes64(InCompressed, CompressedSize, DecompressedSize);
191 Если (OffsetToCompressedData == 0)
193   Возвращает false
197 Вызывает check(OffsetToCompressedData + CompressedSize <= InCompressed.Num())
199 Объявляет — void* DestinationBuffer = FMemory::Malloc(DecompressedSize);
200 Если (DestinationBuffer == 0)
202   Возвращает false
205 Записывает в OutDestinationBufferSize значение DecompressedSize
206 Записывает в OutDestinationBuffer значение DestinationBuffer
208 Если (FOodleDataCompression::DecompressParallel(DestinationBuffer, DecompressedSize, InCompressed.GetData() + OffsetToCompressedData, CompressedSize) == false)
210   Вызывает FMemory::Free(DestinationBuffer)
211   Записывает в OutDestinationBuffer значение 0
212   Возвращает false
215 Возвращает true
```

<a id="sym-1188958"></a>

## LZ4_malloc

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 215 · prototype

```
void * LZ4_malloc(size_t s)
```

Комментарий исходника

```
memory management functions can be customized by user project.
Below functions must exist somewhere in the Project
and be available at link time
```

<a id="sym-1188959"></a>

## LZ4_calloc

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 216 · prototype

```
void * LZ4_calloc(size_t n,size_t s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188960"></a>

## LZ4_free

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 217 · prototype

```
void LZ4_free(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1188961"></a>

## LZ4_isAligned

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 284 · function

```
int LZ4_isAligned(const void * ptr,size_t alignment)
```

AST · строки 284–287

```
286 Возвращает ((size_t)ptr & (alignment -1)) == 0
```

<a id="sym-1188962"></a>

## LZ4_isLittleEndian

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 354 · function

```
unsigned LZ4_isLittleEndian(void)
```

AST · строки 354–358

```
356 Объявляет — const union { U32 u; BYTE c[4]; } one = { 1 };
357 Возвращает one.c[0]
```

<a id="sym-1188963"></a>

## LZ4_read16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 364 · function

```
U16 LZ4_read16(const void * memPtr)
```

AST · строки 364–364

```
364 Возвращает *(const U16*) memPtr
```

<a id="sym-1188964"></a>

## LZ4_read32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 365 · function

```
U32 LZ4_read32(const void * memPtr)
```

AST · строки 365–365

```
365 Возвращает *(const U32*) memPtr
```

<a id="sym-1188965"></a>

## LZ4_read_ARCH

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 366 · function

```
reg_t LZ4_read_ARCH(const void * memPtr)
```

AST · строки 366–366

```
366 Возвращает *(const reg_t*) memPtr
```

<a id="sym-1188966"></a>

## LZ4_write16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 368 · function

```
void LZ4_write16(void * memPtr,U16 value)
```

AST · строки 368–368

```
368 Записывает в *(U16*)memPtr значение value
```

<a id="sym-1188967"></a>

## LZ4_write32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 369 · function

```
void LZ4_write32(void * memPtr,U32 value)
```

AST · строки 369–369

```
369 Записывает в *(U32*)memPtr значение value
```

<a id="sym-1188968"></a>

## LZ4_read16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 377 · function

```
U16 LZ4_read16(const void * ptr)
```

AST · строки 377–377

```
377 Возвращает ((const LZ4_unalign*)ptr)->u16
```

<a id="sym-1188969"></a>

## LZ4_read32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 378 · function

```
U32 LZ4_read32(const void * ptr)
```

AST · строки 378–378

```
378 Возвращает ((const LZ4_unalign*)ptr)->u32
```

<a id="sym-1188970"></a>

## LZ4_read_ARCH

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 379 · function

```
reg_t LZ4_read_ARCH(const void * ptr)
```

AST · строки 379–379

```
379 Возвращает ((const LZ4_unalign*)ptr)->uArch
```

<a id="sym-1188971"></a>

## LZ4_write16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 381 · function

```
void LZ4_write16(void * memPtr,U16 value)
```

AST · строки 381–381

```
381 Записывает в ((LZ4_unalign*)memPtr)->u16 значение value
```

<a id="sym-1188972"></a>

## LZ4_write32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 382 · function

```
void LZ4_write32(void * memPtr,U32 value)
```

AST · строки 382–382

```
382 Записывает в ((LZ4_unalign*)memPtr)->u32 значение value
```

<a id="sym-1188973"></a>

## LZ4_read16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 386 · function

```
U16 LZ4_read16(const void * memPtr)
```

AST · строки 386–389

```
388 Объявляет — U16 val;
388 Вызывает LZ4_memcpy(&val, memPtr, sizeof(val))
388 Возвращает val
```

<a id="sym-1188974"></a>

## LZ4_read32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 391 · function

```
U32 LZ4_read32(const void * memPtr)
```

AST · строки 391–394

```
393 Объявляет — U32 val;
393 Вызывает LZ4_memcpy(&val, memPtr, sizeof(val))
393 Возвращает val
```

<a id="sym-1188975"></a>

## LZ4_read_ARCH

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 396 · function

```
reg_t LZ4_read_ARCH(const void * memPtr)
```

AST · строки 396–399

```
398 Объявляет — reg_t val;
398 Вызывает LZ4_memcpy(&val, memPtr, sizeof(val))
398 Возвращает val
```

<a id="sym-1188976"></a>

## LZ4_write16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 401 · function

```
void LZ4_write16(void * memPtr,U16 value)
```

AST · строки 401–404

```
403 Вызывает LZ4_memcpy(memPtr, &value, sizeof(value))
```

<a id="sym-1188977"></a>

## LZ4_write32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 406 · function

```
void LZ4_write32(void * memPtr,U32 value)
```

AST · строки 406–409

```
408 Вызывает LZ4_memcpy(memPtr, &value, sizeof(value))
```

<a id="sym-1188978"></a>

## LZ4_readLE16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 414 · function

```
U16 LZ4_readLE16(const void * memPtr)
```

AST · строки 414–422

```
416 Если (LZ4_isLittleEndian())
417   Возвращает LZ4_read16(memPtr)
418 Иначе
419   Объявляет — const BYTE* p = (const BYTE*)memPtr;
420   Возвращает (U16)((U16)p[0] + (p[1]<<8))
```

<a id="sym-1188979"></a>

## LZ4_writeLE16

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 424 · function

```
void LZ4_writeLE16(void * memPtr,U16 value)
```

AST · строки 424–433

```
426 Если (LZ4_isLittleEndian())
427   Вызывает LZ4_write16(memPtr, value)
428 Иначе
429   Объявляет — BYTE* p = (BYTE*)memPtr;
430   Записывает в p[0] значение (BYTE) value
431   Записывает в p[1] значение (BYTE)(value>>8)
```

<a id="sym-1188980"></a>

## LZ4_wildCopy8

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 437 · function

```
LZ4_FORCE_INLINE void LZ4_wildCopy8(void * dstPtr,const void * srcPtr,void * dstEnd)
```

AST · строки 437–444

```
439 Объявляет — BYTE* d = (BYTE*)dstPtr;
440 Объявляет — const BYTE* s = (const BYTE*)srcPtr;
441 Объявляет — BYTE* const e = (BYTE*)dstEnd;
443 Тело цикла — do
443   Вызывает LZ4_memcpy(d,s,8)
443   Обновляет d операцией += с 8
443   Обновляет s операцией += с 8
443 Условие продолжения — (d<e)
```

<a id="sym-1188981"></a>

## LZ4_memcpy_using_offset_base

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 468 · function

```
LZ4_FORCE_INLINE void LZ4_memcpy_using_offset_base(BYTE * dstPtr,const BYTE * srcPtr,BYTE * dstEnd,const size_t offset)
```

AST · строки 468–488

```
470 Вызывает assert(srcPtr + offset == dstPtr)
471 Если (offset < 8)
472   Вызывает LZ4_write32(dstPtr, 0)
473   Записывает в dstPtr[0] значение srcPtr[0]
474   Записывает в dstPtr[1] значение srcPtr[1]
475   Записывает в dstPtr[2] значение srcPtr[2]
476   Записывает в dstPtr[3] значение srcPtr[3]
477   Обновляет srcPtr операцией += с inc32table[offset]
478   Вызывает LZ4_memcpy(dstPtr+4, srcPtr, 4)
479   Обновляет srcPtr операцией -= с dec64table[offset]
480   Обновляет dstPtr операцией += с 8
481 Иначе
482   Вызывает LZ4_memcpy(dstPtr, srcPtr, 8)
483   Обновляет dstPtr операцией += с 8
484   Обновляет srcPtr операцией += с 8
487 Вызывает LZ4_wildCopy8(dstPtr, srcPtr, dstEnd)
```

<a id="sym-1188982"></a>

## LZ4_wildCopy32

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 494 · function

```
LZ4_FORCE_INLINE void LZ4_wildCopy32(void * dstPtr,const void * srcPtr,void * dstEnd)
```

AST · строки 494–501

```
496 Объявляет — BYTE* d = (BYTE*)dstPtr;
497 Объявляет — const BYTE* s = (const BYTE*)srcPtr;
498 Объявляет — BYTE* const e = (BYTE*)dstEnd;
500 Тело цикла — do
500   Вызывает LZ4_memcpy(d,s,16)
500   Вызывает LZ4_memcpy(d+16,s+16,16)
500   Обновляет d операцией += с 32
500   Обновляет s операцией += с 32
500 Условие продолжения — (d<e)
```

<a id="sym-1188983"></a>

## LZ4_memcpy_using_offset

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 507 · function

```
LZ4_FORCE_INLINE void LZ4_memcpy_using_offset(BYTE * dstPtr,const BYTE * srcPtr,BYTE * dstEnd,const size_t offset)
```

AST · строки 507–545

```
509 Объявляет — BYTE v[8];
511 Вызывает assert(dstEnd >= dstPtr + MINMATCH)
513 Выбор ветви — switch(offset)
514   Ветка 1
515     Вызывает MEM_INIT(v, *srcPtr, 8)
516     Выходит из ближайшего цикла или switch — break;
517   Ветка 2
518     Вызывает LZ4_memcpy(v, srcPtr, 2)
519     Вызывает LZ4_memcpy(&v[2], srcPtr, 2)
520   Ветка препроцессора — #if defined(_MSC_VER) && (_MSC_VER <= 1933) /* MSVC 2022 ver 17.3 or earlier */
521     Операция — # pragma warning(push)
522     Операция — # pragma warning(disable : 6385) /* warning C6385: Reading invalid data from 'v'. */
524   Вызывает CA_SUPPRESS(6385)
525   Вызывает LZ4_memcpy(&v[4], v, 4)
526   Ветка препроцессора — #if defined(_MSC_VER) && (_MSC_VER <= 1933) /* MSVC 2022 ver 17.3 or earlier */
527     Операция — # pragma warning(pop)
529   Выходит из ближайшего цикла или switch — break;
530   Ветка 4
531     Вызывает LZ4_memcpy(v, srcPtr, 4)
532     Вызывает LZ4_memcpy(&v[4], srcPtr, 4)
533     Выходит из ближайшего цикла или switch — break;
534   Ветка default
535     Вызывает LZ4_memcpy_using_offset_base(dstPtr, srcPtr, dstEnd, offset)
536     Завершает вызов без значения
539 Вызывает LZ4_memcpy(dstPtr, v, 8)
540 Обновляет dstPtr операцией += с 8
541 Цикл с условием — while (dstPtr < dstEnd)
542   Вызывает LZ4_memcpy(dstPtr, v, 8)
543   Обновляет dstPtr операцией += с 8
```

<a id="sym-1188984"></a>

## LZ4_NbCommonBytes

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 552 · function

```
unsigned LZ4_NbCommonBytes(reg_t val)
```

AST · строки 552–650

```
554 Вызывает assert(val != 0)
555 Если (LZ4_isLittleEndian())
556   Вызывает CA_SUPPRESS(6239)
557   Если (sizeof(val) == 8)
558     Ветка препроцессора — # if defined(_MSC_VER) && (_MSC_VER >= 1800) && (defined(_M_AMD64) && !defined(_M_ARM64EC)) && !defined(LZ4_FORCE_SW_BITCOUNT)
564       Ветка препроцессора — # if defined(__clang__) && (__clang_major__ < 10)
567         Возвращает (unsigned)__builtin_ia32_tzcnt_u64(val) >> 3
568         Ветка препроцессора — # else
570           Возвращает (unsigned)_tzcnt_u64(val) >> 3
572       Ветка препроцессора — # elif defined(_MSC_VER) && defined(_WIN64) && !defined(LZ4_FORCE_SW_BITCOUNT)
573         Объявляет — unsigned long r = 0;
574         Вызывает _BitScanForward64(&r, (U64)val)
575         Возвращает (unsigned)r >> 3
576         Ветка препроцессора — # elif (defined(__clang__) || (defined(__GNUC__) && ((__GNUC__ > 3) || \
579           Возвращает (unsigned)__builtin_ctzll((U64)val) >> 3
580           Ветка препроцессора — # else
581             Объявляет — const U64 m = 0x0101010101010101ULL;
582             Обновляет val операцией ^= с val - 1
583             Возвращает (unsigned)(((U64)((val & (m - 1)) * m)) >> 56)
585   Иначе
586     Ветка препроцессора — # if defined(_MSC_VER) && (_MSC_VER >= 1400) && !defined(LZ4_FORCE_SW_BITCOUNT)
587       Объявляет — unsigned long r;
588       Вызывает _BitScanForward(&r, (U32)val)
589       Возвращает (unsigned)r >> 3
590       Ветка препроцессора — # elif (defined(__clang__) || (defined(__GNUC__) && ((__GNUC__ > 3) || \
593         Возвращает (unsigned)__builtin_ctz((U32)val) >> 3
594         Ветка препроцессора — # else
595           Объявляет — const U32 m = 0x01010101;
596           Возвращает (unsigned)((((val - 1) ^ val) & (m - 1)) * m) >> 24
599 Иначе
600   Вызывает CA_SUPPRESS(6239)
601   Если (sizeof(val)==8)
602     Ветка препроцессора — # if (defined(__clang__) || (defined(__GNUC__) && ((__GNUC__ > 3) || \
605       Возвращает (unsigned)__builtin_clzll((U64)val) >> 3
606       Ветка препроцессора — # else
607         Ветка препроцессора — #if 1
610           Объявляет — static const unsigned char ctz7_tab[128] = { 7, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 4, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 5, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 4, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 6, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 4, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 5, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 4, 0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, };
620           Объявляет — U64 const mask = 0x0101010101010101ULL;
621           Объявляет — U64 const t = (((val >> 8) - mask) | val) & mask;
622           Возвращает ctz7_tab[(t * 0x0080402010080402ULL) >> 57]
623           Ветка препроцессора — #else
627             Объявляет — static const U32 by32 = sizeof(val)*4;
630             Объявляет — unsigned r;
631             Если (!(val>>by32))
631               Записывает в r значение 4
631             Иначе
631               Записывает в r значение 0
631               Обновляет val операцией >>= с by32
632             Если (!(val>>16))
632               Обновляет r операцией += с 2
632               Обновляет val операцией >>= с 8
632             Иначе
632               Обновляет val операцией >>= с 24
633             Обновляет r операцией += с (!val)
634             Возвращает r
637   Иначе
638     Ветка препроцессора — # if (defined(__clang__) || (defined(__GNUC__) && ((__GNUC__ > 3) || \
641       Возвращает (unsigned)__builtin_clz((U32)val) >> 3
642       Ветка препроцессора — # else
643         Обновляет val операцией >>= с 8
644         Записывает в val значение ((((val + 0x00FFFF00) | 0x00FFFFFF) + val) | (val + 0x00FF0000)) >> 24
646         Возвращает (unsigned)val ^ 3
```

<a id="sym-1188985"></a>

## LZ4_count

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 655 · function

```
LZ4_FORCE_INLINE unsigned LZ4_count(const BYTE * pIn,const BYTE * pMatch,const BYTE * pInLimit)
```

AST · строки 655–679

```
657 Объявляет — const BYTE* const pStart = pIn;
659 Если (likely(pIn < pInLimit-(STEPSIZE-1)))
660   Объявляет — reg_t const diff = LZ4_read_ARCH(pMatch) ^ LZ4_read_ARCH(pIn);
661   Если (!diff)
662     Обновляет pIn операцией += с STEPSIZE
662     Обновляет pMatch операцией += с STEPSIZE
663   Иначе
664     Возвращает LZ4_NbCommonBytes(diff)
667 Цикл с условием — while (likely(pIn < pInLimit-(STEPSIZE-1)))
668   Объявляет — reg_t const diff = LZ4_read_ARCH(pMatch) ^ LZ4_read_ARCH(pIn);
669   Если (!diff)
669     Обновляет pIn операцией += с STEPSIZE
669     Обновляет pMatch операцией += с STEPSIZE
669     Переходит к следующей итерации — continue;
670   Обновляет pIn операцией += с LZ4_NbCommonBytes(diff)
671   Возвращает (unsigned)(pIn - pStart)
674 Вызывает CA_SUPPRESS(6239)
675 Если ((STEPSIZE==8) && (pIn<(pInLimit-3)) && (LZ4_read32(pMatch) == LZ4_read32(pIn)))
675   Обновляет pIn операцией += с 4
675   Обновляет pMatch операцией += с 4
676 Если ((pIn<(pInLimit-1)) && (LZ4_read16(pMatch) == LZ4_read16(pIn)))
676   Обновляет pIn операцией += с 2
676   Обновляет pMatch операцией += с 2
677 Если ((pIn<pInLimit) && (*pMatch == *pIn))
677   Операция — pIn++
678 Возвращает (unsigned)(pIn - pStart)
```

<a id="sym-1188986"></a>

## LZ4_versionNumber

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 725 · function

```
int LZ4_versionNumber(void)
```

AST · строки 725–725

```
725 Возвращает LZ4_VERSION_NUMBER
```

<a id="sym-1188987"></a>

## LZ4_versionString

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 726 · function

```
const char * LZ4_versionString(void)
```

AST · строки 726–726

```
726 Возвращает LZ4_VERSION_STRING
```

<a id="sym-1188988"></a>

## LZ4_compressBound

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 727 · function

```
int LZ4_compressBound(int isize)
```

Возвращает результат LZ4_COMPRESSBOUND с аргументами isize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает LZ4_COMPRESSBOUND(isize)
```

<a id="sym-1188989"></a>

## LZ4_sizeofState

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 728 · function

```
int LZ4_sizeofState(void)
```

Возвращает результат sizeof с аргументами LZ4_stream_t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–728

```
728 Возвращает sizeof(LZ4_stream_t)
```

<a id="sym-1188990"></a>

## LZ4_compress_forceExtDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 738 · prototype

```
int LZ4_compress_forceExtDict(LZ4_stream_t * LZ4_dict,const char * source,char * dest,int srcSize)
```

[Разбор связанной реализации](symbols-1190.md#sym-1189022)

<a id="sym-1188991"></a>

## LZ4_decompress_safe_forceExtDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 740 · prototype

```
int LZ4_decompress_safe_forceExtDict(const char * source,char * dest,int compressedSize,int maxOutputSize,const void * dictStart,size_t dictSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2622](symbols-1190.md#sym-1189046)

<a id="sym-1188992"></a>

## LZ4_decompress_safe_partial_forceExtDict

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 743 · prototype

```
int LZ4_decompress_safe_partial_forceExtDict(const char * source,char * dest,int compressedSize,int targetOutputSize,int dstCapacity,const void * dictStart,size_t dictSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2637](symbols-1190.md#sym-1189047)

<a id="sym-1188993"></a>

## LZ4_hash4

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 753 · function

```
LZ4_FORCE_INLINE U32 LZ4_hash4(U32 sequence,tableType_t const tableType)
```

AST · строки 753–759

```
755 Если (tableType == byU16)
756   Возвращает ((sequence * 2654435761U) >> ((MINMATCH*8)-(LZ4_HASHLOG+1)))
757 Иначе
758   Возвращает ((sequence * 2654435761U) >> ((MINMATCH*8)-LZ4_HASHLOG))
```

<a id="sym-1188994"></a>

## LZ4_hash5

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 761 · function

```
LZ4_FORCE_INLINE U32 LZ4_hash5(U64 sequence,tableType_t const tableType)
```

AST · строки 761–771

```
763 Объявляет — const U32 hashLog = (tableType == byU16) ? LZ4_HASHLOG+1 : LZ4_HASHLOG;
764 Если (LZ4_isLittleEndian())
765   Объявляет — const U64 prime5bytes = 889523592379ULL;
766   Возвращает (U32)(((sequence << 24) * prime5bytes) >> (64 - hashLog))
767 Иначе
768   Объявляет — const U64 prime8bytes = 11400714785074694791ULL;
769   Возвращает (U32)(((sequence >> 24) * prime8bytes) >> (64 - hashLog))
```

<a id="sym-1188995"></a>

## LZ4_hashPosition

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 773 · function

```
LZ4_FORCE_INLINE U32 LZ4_hashPosition(const void * const p,tableType_t const tableType)
```

AST · строки 773–778

```
775 Вызывает CA_SUPPRESS(6239)
776 Если ((sizeof(reg_t)==8) && (tableType != byU16))
776   Возвращает LZ4_hash5(LZ4_read_ARCH(p), tableType)
777 Возвращает LZ4_hash4(LZ4_read32(p), tableType)
```

<a id="sym-1188996"></a>

## LZ4_clearHash

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 780 · function

```
LZ4_FORCE_INLINE void LZ4_clearHash(U32 h,void * tableBase,tableType_t const tableType)
```

AST · строки 780–790

```
782 Выбор ветви — switch (tableType)
784   Ветка default
785   Ветка clearedTable
785     Вызывает assert(0)
785     Завершает вызов без значения
786   Ветка byPtr
786     Объявляет — const BYTE** hashTable = (const BYTE**)tableBase;
786     Записывает в hashTable[h] значение NULL
786     Завершает вызов без значения
787   Ветка byU32
787     Объявляет — U32* hashTable = (U32*) tableBase;
787     Записывает в hashTable[h] значение 0
787     Завершает вызов без значения
788   Ветка byU16
788     Объявляет — U16* hashTable = (U16*) tableBase;
788     Записывает в hashTable[h] значение 0
788     Завершает вызов без значения
```

<a id="sym-1188997"></a>

## LZ4_putIndexOnHash

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 792 · function

```
LZ4_FORCE_INLINE void LZ4_putIndexOnHash(U32 idx,U32 h,void * tableBase,tableType_t const tableType)
```

AST · строки 792–802

```
794 Выбор ветви — switch (tableType)
796   Ветка default
797   Ветка clearedTable
798   Ветка byPtr
798     Вызывает assert(0)
798     Завершает вызов без значения
799   Ветка byU32
799     Объявляет — U32* hashTable = (U32*) tableBase;
799     Записывает в hashTable[h] значение idx
799     Завершает вызов без значения
800   Ветка byU16
800     Объявляет — U16* hashTable = (U16*) tableBase;
800     Вызывает assert(idx < 65536)
800     Записывает в hashTable[h] значение (U16)idx
800     Завершает вызов без значения
```

<a id="sym-1188998"></a>

## LZ4_putPositionOnHash

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 804 · function

```
LZ4_FORCE_INLINE void LZ4_putPositionOnHash(const BYTE * p,U32 h,void * tableBase,tableType_t const tableType,const BYTE * srcBase)
```

AST · строки 804–815

```
808 Выбор ветви — switch (tableType)
810   Ветка clearedTable
810     Вызывает assert(0)
810     Завершает вызов без значения
811   Ветка byPtr
811     Объявляет — const BYTE** hashTable = (const BYTE**)tableBase;
811     Записывает в hashTable[h] значение p
811     Завершает вызов без значения
812   Ветка byU32
812     Объявляет — U32* hashTable = (U32*) tableBase;
812     Записывает в hashTable[h] значение (U32)(p-srcBase)
812     Завершает вызов без значения
813   Ветка byU16
813     Объявляет — U16* hashTable = (U16*) tableBase;
813     Записывает в hashTable[h] значение (U16)(p-srcBase)
813     Завершает вызов без значения
```

<a id="sym-1188999"></a>

## LZ4_putPosition

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 817 · function

```
LZ4_FORCE_INLINE void LZ4_putPosition(const BYTE * p,void * tableBase,tableType_t tableType,const BYTE * srcBase)
```

AST · строки 817–821

```
819 Объявляет — U32 const h = LZ4_hashPosition(p, tableType);
820 Вызывает LZ4_putPositionOnHash(p, h, tableBase, tableType, srcBase)
```

<a id="sym-1189000"></a>

## LZ4_getIndexOnHash

Source/Runtime/Core/Private/Compression/lz4.cpp, строка 829 · function

```
LZ4_FORCE_INLINE U32 LZ4_getIndexOnHash(U32 h,const void * tableBase,tableType_t tableType)
```

AST · строки 829–843

```
831 Вызывает LZ4_STATIC_ASSERT(LZ4_MEMORY_USAGE > 2)
832 Если (tableType == byU32)
833   Объявляет — const U32* const hashTable = (const U32*) tableBase;
834   Вызывает assert(h < (1U << (LZ4_MEMORY_USAGE-2)))
835   Возвращает hashTable[h]
837 Если (tableType == byU16)
838   Объявляет — const U16* const hashTable = (const U16*) tableBase;
839   Вызывает assert(h < (1U << (LZ4_MEMORY_USAGE-1)))
840   Возвращает hashTable[h]
842 Вызывает assert(0)
842 Возвращает 0
```

