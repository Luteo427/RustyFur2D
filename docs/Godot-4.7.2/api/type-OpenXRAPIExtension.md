# OpenXRAPIExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRAPIExtension.xml)

Делает API OpenXR доступным для GDExtension.

[OpenXRAPIExtension](type-OpenXRAPIExtension.md) делает OpenXR доступным для GDExtension. Он предоставляет API OpenXR для GDExtension через метод `get_instance_proc_addr` и экземпляр OpenXR через `get_instance`. 
Он также предоставляет методы для запроса статуса инициализации OpenXR и вспомогательные методы для простоты использования API с GDExtension.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XrResult documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrResult.html)
- [XrInstance documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrInstance.html)
- [XrSpace documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSpace.html)
- [XrSession documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSession.html)
- [XrSystemId documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSystemId.html)
- [xrBeginSession documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/xrBeginSession.html)
- [XrPosef documentation](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrPosef.html)

## Методы

<a id="entry-6380efe3e3a2c3"></a>

### `action_get_handle(action: RID) → int`

[openxr_api_extension.cpp, строка 250](../source/modules/cd8b0252f5e17a.html#f25)

Возвращает соответствующий дескриптор OpenXR `XrAction` для указанного RID действия.

<a id="entry-2e49973bff1ac8"></a>

### `begin_debug_label_region(label_name: String) → void`

[openxr_api_extension.cpp, строка 178](../source/modules/cd8b0252f5e17a.html#f12)

Начинает новую область отладочной метки, эта метка будет сообщаться в отладочных сообщениях для любых вызовов, следующих за этим, пока не будет вызван `end_debug_label_region`. Отладочные метки могут быть сложены.

<a id="entry-660f013763304b"></a>

### `can_render() → bool`

[openxr_api_extension.cpp, строка 240](../source/modules/cd8b0252f5e17a.html#f23)

Возвращает `true`, если OpenXR инициализирован для рендеринга с областью просмотра XR.

<a id="entry-e99b491fc8cdae"></a>

### `end_debug_label_region() → void`

[openxr_api_extension.cpp, строка 184](../source/modules/cd8b0252f5e17a.html#f13)

Отмечает конец области отладочной метки. Удаляет последнюю область отладочной метки, добавленную вызовом `begin_debug_label_region`.

<a id="entry-614b1bbb21a9c4"></a>

### `find_action(name: String, action_set: RID) → RID`

[openxr_api_extension.cpp, строка 245](../source/modules/cd8b0252f5e17a.html#f24)

Возвращает [RID](type-RID.md), соответствующий `Действию` совпадающего имени, при необходимости ограниченному указанным набором действий.

<a id="entry-3d27fa43bda849"></a>

### `get_error_string(result: int) → String`

[openxr_api_extension.cpp, строка 162](../source/modules/cd8b0252f5e17a.html#f9)

Возвращает строку ошибки для указанного [XrResult](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrResult.html).

<a id="entry-eff130dcc0c415"></a>

### `get_hand_tracker(hand_index: int) → int`

[openxr_api_extension.cpp, строка 256](../source/modules/cd8b0252f5e17a.html#f26)

Возвращает соответствующий дескриптор `XRHandTrackerEXT` для заданного значения индекса руки.

<a id="entry-e260be518860b1"></a>

### `get_instance() → int`

[openxr_api_extension.cpp, строка 121](../source/modules/cd8b0252f5e17a.html#f2)

Возвращает [XrInstance](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrInstance.html), созданный во время инициализации API OpenXR.

<a id="entry-e55f58755cbab8"></a>

### `get_instance_proc_addr(name: String) → int`

[openxr_api_extension.cpp, строка 151](../source/modules/cd8b0252f5e17a.html#f8)

Возвращает указатель функции OpenXR с указанным именем, приведенный к целому числу. Если функция с указанным именем не существует, метод возвращает `0`.
**Примечание:** `openxr/util.h` содержит служебные макросы для получения функций OpenXR, например, `GDEXTENSION_INIT_XR_FUNC_V(xrCreateAction)`.

<a id="entry-5b774f0dd22b83"></a>

### `get_next_frame_time() → int`

[openxr_api_extension.cpp, строка 231](../source/modules/cd8b0252f5e17a.html#f22)

Возвращает прогнозируемое время отображения следующего кадра.

<a id="entry-0d24ee42bcc783"></a>

### `get_openxr_version() → int`

[openxr_api_extension.cpp, строка 116](../source/modules/cd8b0252f5e17a.html#f1)

Возвращает версию OpenXR, которая была инициализирована. Действительна только после создания экземпляра OpenXR. См. [XR_MAKE_VERSION](https://registry.khronos.org/OpenXR/specs/1.1/html/xrspec.html#XR_MAKE_VERSION) для получения информации о том, как рассчитывается версия.

<a id="entry-0aef562e29124e"></a>

### `get_play_space() → int`

[openxr_api_extension.cpp, строка 221](../source/modules/cd8b0252f5e17a.html#f20)

Возвращает игровое пространство, которое представляет собой [XrSpace](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSpace.html), приведенное к целому числу.

<a id="entry-4183f33f58fa58"></a>

### `get_predicted_display_time() → int`

[openxr_api_extension.cpp, строка 226](../source/modules/cd8b0252f5e17a.html#f21)

Возвращает прогнозируемое время отображения текущего кадра.

<a id="entry-a75a440b80d9ab"></a>

### `get_projection_layer() → int`

[openxr_api_extension.cpp, строка 379](../source/modules/cd8b0252f5e17a.html#f47)

Возвращает указатель на структуру `XrCompositionLayerProjection` состояния рендеринга.
**Примечание:** Этот метод следует вызывать только из потока рендеринга.

<a id="entry-e0af5e40223f37"></a>

### `get_render_state_z_far() → float`

[openxr_api_extension.cpp, строка 307](../source/modules/cd8b0252f5e17a.html#f36)

Возвращает значение дальней границы усеченной пирамиды видимости камеры.
**Примечание:** Это доступно только в потоке рендеринга.

<a id="entry-70f39d6ed6b4fd"></a>

### `get_render_state_z_near() → float`

[openxr_api_extension.cpp, строка 301](../source/modules/cd8b0252f5e17a.html#f35)

Возвращает ближнее граничное значение пирамиды видимости камеры.
**Примечание:** Это доступно только в потоке рендеринга.

<a id="entry-d8762da4fb75df"></a>

### `get_session() → int`

[openxr_api_extension.cpp, строка 131](../source/modules/cd8b0252f5e17a.html#f4)

Возвращает сеанс OpenXR, который представляет собой [XrSession](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSession.html), преобразованный в целое число.

<a id="entry-b54d19ec815d20"></a>

### `get_supported_swapchain_formats() → PackedInt64Array`

[openxr_api_extension.cpp, строка 328](../source/modules/cd8b0252f5e17a.html#f40)

Возвращает массив поддерживаемых форматов цепочки обмена.

<a id="entry-7adf4b6478e150"></a>

### `get_swapchain_format_name(swapchain_format: int) → String`

[openxr_api_extension.cpp, строка 167](../source/modules/cd8b0252f5e17a.html#f10)

Возвращает имя указанного формата цепочки обмена.

<a id="entry-ae883e477092e4"></a>

### `get_system_id() → int`

[openxr_api_extension.cpp, строка 126](../source/modules/cd8b0252f5e17a.html#f3)

Возвращает идентификатор (ID) системы, который представляет собой [XrSystemId](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSystemId.html), преобразованный в целое число.

<a id="entry-d2299b912915c0"></a>

### `get_view_configuration() → int`

[openxr_api_extension.cpp, строка 201](../source/modules/cd8b0252f5e17a.html#f16)

Модификаторы `const`

Возвращает тип конфигурации вида, который представляет собой [XrViewConfigurationType](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrViewConfigurationType.html) преобразованный в целое число.

<a id="entry-827a730cb977af"></a>

### `get_view_count() → int`

[openxr_api_extension.cpp, строка 196](../source/modules/cd8b0252f5e17a.html#f15)

Модификаторы `const`

Возвращает количество вида. Обычно это два, по одному для каждого глаза, но может отличаться в зависимости от конфигурации вида.

<a id="entry-e2140125b8ea9c"></a>

### `insert_debug_label(label_name: String) → void`

[openxr_api_extension.cpp, строка 190](../source/modules/cd8b0252f5e17a.html#f14)

Вставляет метку отладки, эта метка отображается в любом отладочном сообщении, полученном в результате последующих вызовов OpenXR, пока не будет вызван любой из методов `begin_debug_label_region`, `end_debug_label_region` или `insert_debug_label`.

<a id="entry-0d9704e94b418f"></a>

### `is_environment_blend_mode_alpha_supported() → int`

Перечисление результата `OpenXRAPIExtension.OpenXRAlphaBlendModeSupport`

Возвращает `OpenXRAPIExtension.OpenXRAlphaBlendModeSupport`, указывающий, поддерживается ли `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND` на самом деле, эмулируется или не поддерживается вообще.

<a id="entry-cf762d65de5c15"></a>

### `is_initialized() → bool`

[openxr_api_extension.cpp, строка 206](../source/modules/cd8b0252f5e17a.html#f17)

Возвращает `true`, если OpenXR инициализирован.

<a id="entry-d75c82f3977afc"></a>

### `is_running() → bool`

[openxr_api_extension.cpp, строка 211](../source/modules/cd8b0252f5e17a.html#f18)

Возвращает `true`, если OpenXR запущен ([xrBeginSession](https://registry.khronos.org/OpenXR/specs/1.0/man/html/xrBeginSession.html) был успешно вызван и цепочки обмена были созданы).

<a id="entry-a5e423eede7889"></a>

### `openxr_is_enabled(check_run_in_editor: bool) → bool`

[openxr_api_extension.cpp, строка 146](../source/modules/cd8b0252f5e17a.html#f7)

Модификаторы `static`

Возвращает `true`, если OpenXR включен.

<a id="entry-ba077324e7cbfe"></a>

### `openxr_swapchain_acquire(swapchain: int) → void`

[openxr_api_extension.cpp, строка 357](../source/modules/cd8b0252f5e17a.html#f44)

Получает изображение предоставленной цепочки обмена.

<a id="entry-e2c58d6cfb6808"></a>

### `openxr_swapchain_create(create_flags: int, usage_flags: int, swapchain_format: int, width: int, height: int, sample_count: int, array_size: int) → int`

[openxr_api_extension.cpp, строка 333](../source/modules/cd8b0252f5e17a.html#f41)

Возвращает указатель на новую цепочку обмена, созданную с использованием предоставленных параметров.

<a id="entry-1b9c5ee95dbb56"></a>

### `openxr_swapchain_free(swapchain: int) → void`

[openxr_api_extension.cpp, строка 341](../source/modules/cd8b0252f5e17a.html#f42)

Уничтожает предоставленную цепочку обмена и освобождает ее из памяти.

<a id="entry-268b3523d94b3f"></a>

### `openxr_swapchain_get_image(swapchain: int) → RID`

[openxr_api_extension.cpp, строка 365](../source/modules/cd8b0252f5e17a.html#f45)

Возвращает RID предоставленного образа цепочки обмена.

<a id="entry-7331f4285a2a28"></a>

### `openxr_swapchain_get_swapchain(swapchain: int) → int`

[openxr_api_extension.cpp, строка 349](../source/modules/cd8b0252f5e17a.html#f43)

Возвращает дескриптор `XrSwapchain` предоставленной цепочки обмена.

<a id="entry-79b3689f1f1115"></a>

### `openxr_swapchain_release(swapchain: int) → void`

[openxr_api_extension.cpp, строка 372](../source/modules/cd8b0252f5e17a.html#f46)

Выпускает образ предоставленной цепочки обмена.

<a id="entry-4491c6a80b627b"></a>

### `register_composition_layer_provider(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 261](../source/modules/cd8b0252f5e17a.html#f27)

Регистрирует указанное расширение в качестве поставщика слоя композиции.
**Примечание:** Этот метод нельзя вызвать после начала сессии OpenXR. Однако его можно вызвать в `OpenXRExtensionWrapper._on_session_created`.

<a id="entry-665886319dd2fc"></a>

### `register_frame_info_extension(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 281](../source/modules/cd8b0252f5e17a.html#f31)

Регистрирует указанное расширение как изменяющее информацию о кадре с помощью виртуальных методов `OpenXRExtensionWrapper._set_frame_wait_info_and_get_next_pointer`, `OpenXRExtensionWrapper._set_view_locate_info_and_get_next_pointer` или `OpenXRExtensionWrapper._set_frame_end_info_and_get_next_pointer`.
**Примечание:** Этот метод нельзя вызвать после начала сеанса OpenXR. Однако его можно вызвать в `OpenXRExtensionWrapper._on_session_created`.

<a id="entry-1e54c527b01340"></a>

### `register_projection_layer_extension(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 291](../source/modules/cd8b0252f5e17a.html#f33)

Регистрирует указанное расширение как изменяющее `XrCompositionLayerProjection` с помощью виртуального метода `OpenXRExtensionWrapper._set_projection_layer_and_get_next_pointer`.
**Примечание:** Этот метод нельзя вызвать после начала сессии OpenXR. Однако его можно вызвать в `OpenXRExtensionWrapper._on_session_created`.

<a id="entry-b0294bff5def6c"></a>

### `register_projection_views_extension(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 271](../source/modules/cd8b0252f5e17a.html#f29)

Регистрирует указанное расширение в качестве поставщика дополнительных структур данных для проекционных представлений.
**Примечание:** Этот метод нельзя вызвать после начала сеанса OpenXR. Однако его можно вызвать в `OpenXRExtensionWrapper._on_session_created`.

<a id="entry-a98121ff967a3f"></a>

### `set_custom_play_space(space: const void*) → void`

[openxr_api_extension.cpp, строка 216](../source/modules/cd8b0252f5e17a.html#f19)

Устанавливает ссылочное пространство, используемое OpenXR, на указанное [XrSpace](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrSpace.html) (приводится к `void *`).

<a id="entry-6c5bcb1265d34e"></a>

### `set_emulate_environment_blend_mode_alpha_blend(enabled: bool) → void`

[openxr_api_extension.cpp, строка 394](../source/modules/cd8b0252f5e17a.html#f50)

Если установлено значение `true`, загружается расширение OpenXR, способное эмулировать режим смешивания `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND`.

<a id="entry-fc9a88d0e231fb"></a>

### `set_object_name(object_type: int, object_handle: int, object_name: String) → void`

[openxr_api_extension.cpp, строка 172](../source/modules/cd8b0252f5e17a.html#f11)

Задайте имя объекта OpenXR, используемого для отладочного вывода. `object_type` должен быть допустимым перечислением OpenXR `XrObjectType`, а `object_handle` должен быть допустимым дескриптором объекта OpenXR.

<a id="entry-5b6f4599b3669d"></a>

### `set_render_region(render_region: Rect2i) → void`

[openxr_api_extension.cpp, строка 384](../source/modules/cd8b0252f5e17a.html#f48)

Устанавливает область рендеринга на `render_region`, переопределяя прямоугольник обычной цели рендеринга.

<a id="entry-8e9dfe6dd55fb7"></a>

### `set_velocity_depth_texture(render_target: RID) → void`

[openxr_api_extension.cpp, строка 318](../source/modules/cd8b0252f5e17a.html#f38)

Устанавливает цель рендеринга текстуры глубины скорости.

<a id="entry-257e76d0c87298"></a>

### `set_velocity_target_size(target_size: Vector2i) → void`

[openxr_api_extension.cpp, строка 323](../source/modules/cd8b0252f5e17a.html#f39)

Устанавливает целевой размер текстур скорости и глубины скорости.

<a id="entry-3397218216aa34"></a>

### `set_velocity_texture(render_target: RID) → void`

[openxr_api_extension.cpp, строка 313](../source/modules/cd8b0252f5e17a.html#f37)

Устанавливает цель рендеринга текстуры скорости.

<a id="entry-fe9a9feb319b76"></a>

### `transform_from_pose(pose: const void*) → Transform3D`

[openxr_api_extension.cpp, строка 136](../source/modules/cd8b0252f5e17a.html#f5)

Создает [Transform3D](type-Transform3D.md) из [XrPosef](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrPosef.html).

<a id="entry-976c2b430ebe58"></a>

### `unregister_composition_layer_provider(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 266](../source/modules/cd8b0252f5e17a.html#f28)

Отменяет регистрацию указанного расширения в качестве поставщика слоя композиции.
**Примечание:** Эту функцию нельзя вызвать, пока сессия OpenXR еще запущена.

<a id="entry-4909d9a25c3170"></a>

### `unregister_frame_info_extension(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 286](../source/modules/cd8b0252f5e17a.html#f32)

Отменяет регистрацию указанного расширения как изменяющего информацию о кадре.
**Примечание:** Эту функцию нельзя вызвать, пока сессия OpenXR еще запущена.

<a id="entry-d23fcc037fe3f2"></a>

### `unregister_projection_layer_extension(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 296](../source/modules/cd8b0252f5e17a.html#f34)

Отменяет регистрацию указанного расширения как изменяющего `XrCompositionLayerProjection`.
**Примечание:** Эту функцию нельзя вызвать, пока сессия OpenXR еще запущена.

<a id="entry-b8857a0df5e9fb"></a>

### `unregister_projection_views_extension(extension: OpenXRExtensionWrapper) → void`

[openxr_api_extension.cpp, строка 276](../source/modules/cd8b0252f5e17a.html#f30)

Отменяет регистрацию указанного расширения в качестве поставщика дополнительных структур данных для проекционных представлений.
**Примечание:** Эту функцию нельзя вызвать, пока сеанс OpenXR еще запущен.

<a id="entry-086d156352ee93"></a>

### `update_main_swapchain_size() → void`

[openxr_api_extension.cpp, строка 389](../source/modules/cd8b0252f5e17a.html#f49)

Запросите рекомендуемое разрешение у среды выполнения OpenXR и обновите размер основной цепочки обменов, если он изменился.

<a id="entry-9fdf82ac468761"></a>

### `xr_result(result: int, format: String, args: Array) → bool`

[openxr_api_extension.cpp, строка 141](../source/modules/cd8b0252f5e17a.html#f6)

Возвращает `true`, если предоставленный [XrResult](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrResult.html) (приведенный к целому числу) успешен. В противном случае возвращает `false` и печатает [XrResult](https://registry.khronos.org/OpenXR/specs/1.0/man/html/XrResult.html), преобразованный в строку, с указанной дополнительной информацией.

## Константы и перечисления

<a id="entry-87e3669c361def"></a>

### `OPENXR_ALPHA_BLEND_MODE_SUPPORT_NONE`

Значение `0` · Перечисление `OpenXRAlphaBlendModeSupport`

Означает, что `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND` вообще не поддерживается.

<a id="entry-c80a1c6b158ccd"></a>

### `OPENXR_ALPHA_BLEND_MODE_SUPPORT_REAL`

Значение `1` · Перечисление `OpenXRAlphaBlendModeSupport`

Означает, что `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND` действительно поддерживается.

<a id="entry-ccccb9583fead6"></a>

### `OPENXR_ALPHA_BLEND_MODE_SUPPORT_EMULATING`

Значение `2` · Перечисление `OpenXRAlphaBlendModeSupport`

Означает, что `XRInterface.XR_ENV_BLEND_MODE_ALPHA_BLEND` эмулируется.

## Реализация в исходниках

- [modules/openxr/openxr_api_extension.compat.inc](../source/modules/7f0ee626f8579b.html)
- [modules/openxr/openxr_api_extension.cpp](../source/modules/cd8b0252f5e17a.html)
