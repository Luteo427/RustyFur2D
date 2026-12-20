# XRInterfaceExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRInterface](type-XRInterface.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRInterfaceExtension.xml)

Базовый класс для расширений интерфейса XR (плагинов).

Внешние плагины интерфейса XR должны наследовать от этого класса.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-013fa9af25a963"></a>

### `_end_frame() → void`

Модификаторы `virtual`

Вызывается, если интерфейс активен и очереди отправлены.

<a id="entry-6f85d49d99717e"></a>

### `_get_anchor_detection_is_enabled() → bool`

Модификаторы `virtual const`

Возвращает `true`, если для этого интерфейса включено обнаружение якорей.

<a id="entry-8b161231f04fe0"></a>

### `_get_camera_feed_id() → int`

Модификаторы `virtual const`

Возвращает идентификатор канала камеры для [CameraFeed](type-CameraFeed.md), зарегистрированного на [CameraServer](type-CameraServer.md), который должен отображаться в качестве фона на устройстве с поддержкой дополненной реальности (если применимо).

<a id="entry-62b75ca9a866da"></a>

### `_get_camera_transform() → Transform3D`

Модификаторы `virtual`

Возвращает [Transform3D](type-Transform3D.md), который позиционирует [XRCamera3D](type-XRCamera3D.md) в мире.

<a id="entry-43549fef0fa20f"></a>

### `_get_capabilities() → int`

Модификаторы `virtual const`

Возвращает возможности этого интерфейса.

<a id="entry-0b008208f61dd0"></a>

### `_get_color_texture() → RID`

Модификаторы `virtual`

Возвращает цветовую текстуру, в которую необходимо преобразовать ее (если применимо).

<a id="entry-fb25ebfb927c6b"></a>

### `_get_depth_texture() → RID`

Модификаторы `virtual`

Возвращает текстуру глубины, в которую следует выполнить рендеринг (если применимо).

<a id="entry-4e89a55b7afaa8"></a>

### `_get_name() → StringName`

Модификаторы `virtual const`

Возвращает имя этого интерфейса.

<a id="entry-0be3fee7a4285c"></a>

### `_get_play_area() → PackedVector3Array`

Модификаторы `virtual const`

Возвращает [PackedVector3Array](type-PackedVector3Array.md), представляющий границы игровых зон (если применимо).

<a id="entry-71c98d926c0180"></a>

### `_get_play_area_mode() → int`

Модификаторы `virtual const`

Перечисление результата `XRInterface.PlayAreaMode`

Возвращает режим игровой зоны, который настраивает нашу игровую зону.

<a id="entry-124407d86168dd"></a>

### `_get_projection_for_view(view: int, aspect: float, z_near: float, z_far: float) → PackedFloat64Array`

Модификаторы `virtual`

Возвращает матрицу проекции для заданного вида в виде [PackedFloat64Array](type-PackedFloat64Array.md).

<a id="entry-43daecc756582a"></a>

### `_get_render_target_size() → Vector2`

Модификаторы `virtual`

Возвращает размер нашей цели рендеринга для этого интерфейса, он переопределяет размер [Viewport](type-Viewport.md), отмеченного как xr viewport.

<a id="entry-61776b7d731666"></a>

### `_get_suggested_pose_names(tracker_name: StringName) → PackedStringArray`

Модификаторы `virtual const`

Возвращает [PackedStringArray](type-PackedStringArray.md) с именами поз, настроенными этим интерфейсом. Обратите внимание, что конфигурация пользователя может переопределить этот список.

<a id="entry-f8d8ea40c02cc3"></a>

### `_get_suggested_tracker_names() → PackedStringArray`

Модификаторы `virtual const`

Возвращает [PackedStringArray](type-PackedStringArray.md) с именами трекеров, настроенными этим интерфейсом. Обратите внимание, что конфигурация пользователя может переопределить этот список.

<a id="entry-60a8941c253694"></a>

### `_get_system_info() → Dictionary`

Модификаторы `virtual const`

Возвращает [Dictionary](type-Dictionary.md) с системной информацией, связанной с этим интерфейсом.

<a id="entry-1d5b5f0cd74f49"></a>

### `_get_tracking_status() → int`

Модификаторы `virtual const`

Перечисление результата `XRInterface.TrackingStatus`

Возвращает текущий статус отслеживания.

<a id="entry-07c74bfdf977d3"></a>

### `_get_transform_for_view(view: int, cam_transform: Transform3D) → Transform3D`

Модификаторы `virtual`

Возвращает [Transform3D](type-Transform3D.md) для заданного вида.

<a id="entry-6f7b9c42da76a7"></a>

### `_get_velocity_texture() → RID`

Модификаторы `virtual`

Возвращает текстуру скорости, в которую нужно рендерить (если применимо).

<a id="entry-d024109f313c3b"></a>

### `_get_view_count() → int`

Модификаторы `virtual`

Возвращает количество представлений, требуемых для этого интерфейса: 1 для моно, 2 для стереоскопического.

<a id="entry-ed0078f0638cdb"></a>

### `_get_vrs_texture() → RID`

Модификаторы `virtual`

Точка входа реализации XRInterfaceExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-fe3c799aee04ce"></a>

### `_get_vrs_texture_format() → int`

Модификаторы `virtual`

Перечисление результата `XRInterface.VRSTextureFormat`

Возвращает формат текстуры, возвращаемой `_get_vrs_texture`.

<a id="entry-765c7f41b5bb88"></a>

### `_initialize() → bool`

Модификаторы `virtual`

Инициализирует интерфейс, возвращает `true` в случае успеха.

<a id="entry-1a60e12f7e9fe9"></a>

### `_is_initialized() → bool`

Модификаторы `virtual const`

Возвращает `true`, если этот интерфейс был инициализирован.

<a id="entry-ce478b1ddf16a9"></a>

### `_post_draw_viewport(render_target: RID, screen_rect: Rect2) → void`

Модификаторы `virtual`

Вызывается после завершения логики отрисовки XR [Viewport](type-Viewport.md).

<a id="entry-e3b2f0bd6263d5"></a>

### `_pre_draw_viewport(render_target: RID) → bool`

Модификаторы `virtual`

Вызывается, если это наш основной [XRInterfaceExtension](type-XRInterfaceExtension.md) перед тем, как мы начнем обрабатывать [Viewport](type-Viewport.md) для каждого активного XR [Viewport](type-Viewport.md), возвращает `true`, если этот viewport должен быть отрисован. Интерфейс XR может вернуть `false`, если пользователь снял гарнитуру и мы можем приостановить отрисовку.

<a id="entry-6bd473e08e147f"></a>

### `_pre_render() → void`

Модификаторы `virtual`

Вызывается, если этот [XRInterfaceExtension](type-XRInterfaceExtension.md) активен до начала рендеринга. Большинство интерфейсов XR синхронизируют отслеживание в этот момент времени.

<a id="entry-0da8cb3d672bc2"></a>

### `_process() → void`

Модификаторы `virtual`

Вызывается, если этот [XRInterfaceExtension](type-XRInterfaceExtension.md) активен до того, как вызывается наш физический и игровой процесс. Большинство интерфейсов XR обновят свои [XRPositionalTracker](type-XRPositionalTracker.md) в этот момент времени.

<a id="entry-cf593c7049d67e"></a>

### `_set_anchor_detection_is_enabled(enabled: bool) → void`

Модификаторы `virtual`

Включает обнаружение якорей на этом интерфейсе, если поддерживается.

<a id="entry-1a3e10870be3f0"></a>

### `_set_play_area_mode(mode: int) → bool`

Модификаторы `virtual const`

Аргумент `mode` · Перечисление `XRInterface.PlayAreaMode`

Установите режим игровой зоны для этого интерфейса.

<a id="entry-cd3f125e2b930e"></a>

### `_supports_play_area_mode(mode: int) → bool`

Модификаторы `virtual const`

Аргумент `mode` · Перечисление `XRInterface.PlayAreaMode`

Возвращает `true`, если этот интерфейс поддерживает этот режим игровой зоны.

<a id="entry-5bcb383ba54305"></a>

### `_trigger_haptic_pulse(action_name: String, tracker_name: StringName, frequency: float, amplitude: float, duration_sec: float, delay_sec: float) → void`

Модификаторы `virtual`

Запускает тактильный импульс, отправляемый на указанный трекер.

<a id="entry-f6dfe4d0a544cf"></a>

### `_uninitialize() → void`

Модификаторы `virtual`

Разблокировать интерфейс.

<a id="entry-7657ce198b21a8"></a>

### `add_blit(render_target: RID, src_rect: Rect2, dst_rect: Rect2i, use_layer: bool, layer: int, apply_lens_distortion: bool, eye_center: Vector2, k1: float, k2: float, upscale: float, aspect_ratio: float) → void`

[xr_interface_extension.cpp, строка 274](../source/servers/7ce8e2a80e0f25.html#f28)

Выводит наши результаты рендеринга на экран, опционально применяя искажение линзы. Это можно вызвать только во время обработки `_commit_views`.

<a id="entry-c80d0b729acb55"></a>

### `get_color_texture() → RID`

[xr_interface_extension.cpp, строка 256](../source/servers/7ce8e2a80e0f25.html#f25)

Запрашивает у реализации XR дескриптор цветовой текстуры. При отсутствии результата возвращается пустой RID.

<a id="entry-4ad8274f683d61"></a>

### `get_depth_texture() → RID`

[xr_interface_extension.cpp, строка 262](../source/servers/7ce8e2a80e0f25.html#f26)

Запрашивает у реализации XR дескриптор текстуры глубины. При отсутствии результата возвращается пустой RID.

<a id="entry-1c3062fbeaf3c9"></a>

### `get_render_target_texture(render_target: RID) → RID`

[xr_interface_extension.cpp, строка 327](../source/servers/7ce8e2a80e0f25.html#f34)

Возвращает допустимый [RID](type-RID.md) для текстуры, в которую следует отрисовать текущий кадр, если это поддерживается интерфейсом.

<a id="entry-08c5af877cc744"></a>

### `get_velocity_texture() → RID`

[xr_interface_extension.cpp, строка 268](../source/servers/7ce8e2a80e0f25.html#f27)

Запрашивает у реализации XR дескриптор текстуры скорости. При отсутствии результата возвращается пустой RID.

## Реализация в исходниках

- [servers/xr/xr_interface_extension.cpp](../source/servers/7ce8e2a80e0f25.html)
