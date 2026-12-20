# Camera3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Camera3D.xml)

Узел камеры, отображает точку обзора.

[Camera3D](type-Camera3D.md) — это специальный узел, который отображает то, что видно из его текущего местоположения. Камеры регистрируются в ближайшем узле [Viewport](type-Viewport.md) (при подъеме по дереву). Только одна камера может быть активна для каждого viewport. Если viewport не доступен при подъеме по дереву, камера зарегистрируется в глобальном viewport. Другими словами, камера просто предоставляет возможности 3D-отображения для [Viewport](type-Viewport.md), и без него сцена, зарегистрированная в этом [Viewport](type-Viewport.md) (или в более высоких viewport), не может быть отображена.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-fa53cbf0006946"></a>

### `clear_current(enable_next: bool = true) → void`

[camera_3d.cpp, строка 375](../source/scene/869bd5ab5246a4.html#f22)

Если это текущая камера, удалить ее из списка текущих. Если `enable_next` равен `true`, запросить сделать текущей следующую камеру, если таковая имеется.

<a id="entry-ed282fa5259dc5"></a>

### `get_camera_projection() → Projection`

[camera_3d.cpp, строка 300](../source/scene/869bd5ab5246a4.html#f15)

Модификаторы `const`

Возвращает проекционную матрицу, которую эта камера использует для рендеринга в связанном с ней окне просмотра. Для работы камера должна быть частью дерева сцены.

<a id="entry-4472f6befd576f"></a>

### `get_camera_rid() → RID`

Модификаторы `const`

Возвращает RID камеры из [RenderingServer](type-RenderingServer.md).

<a id="entry-b9adcf91a18bdf"></a>

### `get_camera_transform() → Transform3D`

[camera_3d.cpp, строка 273](../source/scene/869bd5ab5246a4.html#f13)

Модификаторы `const`

Возвращает преобразование камеры плюс вертикальное (`v_offset`) и горизонтальное (`h_offset`) смещения; и любые другие корректировки, внесенные в положение и ориентацию камеры подклассами камер, такими как [XRCamera3D](type-XRCamera3D.md).

<a id="entry-cc886d6c6c0f46"></a>

### `get_cull_mask_value(layer_number: int) → bool`

[camera_3d.cpp, строка 786](../source/scene/869bd5ab5246a4.html#f58)

Модификаторы `const`

Возвращает, включен ли указанный слой `cull_mask`, учитывая `layer_number` от 1 до 20.

<a id="entry-e5f8a772345060"></a>

### `get_frustum() → Plane[]`

[camera_3d.cpp, строка 792](../source/scene/869bd5ab5246a4.html#f59)

Модификаторы `const`

Возвращает плоскости усеченной пирамиды камеры в единицах мирового пространства как массив [Plane](type-Plane.md) в следующем порядке: ближний, дальний, левый, верхний, правый, нижний. Не путать с `frustum_offset`.

<a id="entry-e06545f4fbcdc4"></a>

### `get_pyramid_shape_rid() → RID`

[camera_3d.cpp, строка 842](../source/scene/869bd5ab5246a4.html#f67)

Возвращает RID пирамидальной формы, охватывающей усеченную пирамиду обзора камеры, игнорируя ближнюю плоскость камеры. Верхушка пирамиды представляет положение камеры.

<a id="entry-8d0614652b2b11"></a>

### `is_position_behind(world_point: Vector3) → bool`

[camera_3d.cpp, строка 458](../source/scene/869bd5ab5246a4.html#f28)

Модификаторы `const`

Возвращает `true`, если заданная позиция находится за камерой (синяя часть связанной диаграммы). [См. эту диаграмму](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/camera3d_position_frustum.png) для обзора методов запроса позиции.
**Примечание:** Позиция, которая возвращает `false`, может все еще находиться за пределами поля зрения камеры.

<a id="entry-6f7a8eaa3c0c26"></a>

### `is_position_in_frustum(world_point: Vector3) → bool`

[camera_3d.cpp, строка 805](../source/scene/869bd5ab5246a4.html#f61)

Модификаторы `const`

Возвращает `true`, если заданная позиция находится внутри пирамиды видимости камеры (зеленая часть связанной диаграммы). [См. эту диаграмму](https://raw.githubusercontent.com/godotengine/godot-docs/master/img/camera3d_position_frustum.png) для обзора методов запроса позиции.

<a id="entry-e8366c52d808f1"></a>

### `make_current() → void`

[camera_3d.cpp, строка 365](../source/scene/869bd5ab5246a4.html#f21)

Делает эту камеру текущей камерой для [Viewport](type-Viewport.md) (см. описание класса). Если узел камеры находится вне дерева сцены, он попытается стать текущим после добавления.

<a id="entry-bfa16a5776d7a8"></a>

### `project_local_ray_normal(screen_point: Vector2) → Vector3`

[camera_3d.cpp, строка 411](../source/scene/869bd5ab5246a4.html#f26)

Модификаторы `const`

Возвращает нормальный вектор из точки экрана, направленный вдоль камеры. Ортогональные камеры нормализуются. Перспективные камеры учитывают перспективу, ширину/высоту экрана и т. д.

<a id="entry-3fad2ece45250e"></a>

### `project_position(screen_point: Vector2, z_depth: float) → Vector3`

[camera_3d.cpp, строка 506](../source/scene/869bd5ab5246a4.html#f31)

Модификаторы `const`

Возвращает трехмерную точку в мировом пространстве, которая сопоставляется с заданной двухмерной координатой в прямоугольнике [Viewport](type-Viewport.md) на плоскости, которая находится на заданном расстоянии `z_depth` от камеры вглубь сцены.

<a id="entry-d723ad5783c645"></a>

### `project_ray_normal(screen_point: Vector2) → Vector3`

[camera_3d.cpp, строка 406](../source/scene/869bd5ab5246a4.html#f25)

Модификаторы `const`

Возвращает вектор нормали в мировом пространстве, который является результатом проецирования точки на прямоугольник [Viewport](type-Viewport.md) обратной проекцией камеры. Это полезно для отбрасывания лучей в форме (origin, normal) для пересечения или выбора объектов.

<a id="entry-615b553596f850"></a>

### `project_ray_origin(screen_point: Vector2) → Vector3`

[camera_3d.cpp, строка 429](../source/scene/869bd5ab5246a4.html#f27)

Модификаторы `const`

Возвращает 3D-позицию в мировом пространстве, которая является результатом проецирования точки на прямоугольник [Viewport](type-Viewport.md) обратной проекцией камеры. Это полезно для отбрасывания лучей в форме (origin, normal) для пересечения или выбора объектов.

<a id="entry-3d9ab48dc8ab40"></a>

### `set_cull_mask_value(layer_number: int, value: bool) → void`

[camera_3d.cpp, строка 774](../source/scene/869bd5ab5246a4.html#f57)

На основе `value` включает или отключает указанный слой в `cull_mask` при заданном `layer_number` от 1 до 20.

<a id="entry-ba8a11bb59ba42"></a>

### `set_frustum(size: float, offset: Vector2, z_near: float, z_far: float) → void`

[camera_3d.cpp, строка 336](../source/scene/869bd5ab5246a4.html#f18)

Устанавливает проекцию камеры в режим усеченного конуса (см. `PROJECTION_FRUSTUM`), указывая `size`, `offset` и плоскости отсечения `z_near` и `z_far` в единицах мирового пространства. Параметр `size` представляет размер ближней плоскости, либо ее ширину, либо высоту в зависимости от значения `keep_aspect`. См. также `frustum_offset`.

<a id="entry-3c125022f80a65"></a>

### `set_orthogonal(size: float, z_near: float, z_far: float) → void`

[camera_3d.cpp, строка 320](../source/scene/869bd5ab5246a4.html#f17)

Устанавливает проекцию камеры в ортогональный режим (см. `PROJECTION_ORTHOGONAL`), указывая `size` и плоскости отсечения `z_near` и `z_far` в единицах мирового пространства.
Кстати, в 3D-играх, которые выглядят как 2D, часто используется эта проекция, где `size` указывается в пикселях.

<a id="entry-cb8560495634c6"></a>

### `set_perspective(fov: float, z_near: float, z_far: float) → void`

[camera_3d.cpp, строка 305](../source/scene/869bd5ab5246a4.html#f16)

Устанавливает проекцию камеры в режим перспективы (см. `PROJECTION_PERSPECTIVE`), указывая угол `fov` (поле зрения) в градусах, а также плоскости отсечения `z_near` и `z_far` в единицах мирового пространства.

<a id="entry-71a97adb026865"></a>

### `unproject_position(world_point: Vector3) → Vector2`

[camera_3d.cpp, строка 482](../source/scene/869bd5ab5246a4.html#f30)

Модификаторы `const`

Возвращает 2D-координату в прямоугольнике [Viewport](type-Viewport.md), которая сопоставляется с заданной 3D-точкой в мировом пространстве.
**Примечание:** При использовании этого для позиционирования элементов GUI в 3D-окне просмотра используйте `is_position_behind`, чтобы предотвратить их появление, если 3D-точка находится за камерой:


```
# Этот блок кода является частью скрипта, наследуемого от Node3D.
# `control` — это ссылка на узел, наследуемый от Control.
control.visible = not get_viewport().get_camera_3d().is_position_behind(global_transform.origin)
control.position = get_viewport().get_camera_3d().unproject_position(global_transform.origin)
```

## Свойства

<a id="entry-8367382b8559ea"></a>

### `attributes`

Тип `CameraAttributes` · Запись `set_attributes` · Чтение `get_attributes`

[CameraAttributes](type-CameraAttributes.md) для использования с этой камерой.

<a id="entry-d040c8ac52c302"></a>

### `compositor`

Тип `Compositor` · Запись `set_compositor` · Чтение `get_compositor`

[Compositor](type-Compositor.md), который будет использоваться для этой камеры.

<a id="entry-aab728b40d7920"></a>

### `cull_mask`

Тип `int` · Запись `set_cull_mask` · Чтение `get_cull_mask` · По умолчанию `1048575`

Маска отбраковки, описывающая, какие `VisualInstance3D.layers` визуализируются этой камерой. По умолчанию визуализируются все 20 видимых пользователю слоев.
**Примечание:** Поскольку `cull_mask` позволяет хранить в общей сложности 32 слоя, есть еще 12 слоев, которые используются только внутренне движком и не отображаются в редакторе. Установка `cull_mask` с помощью скрипта позволяет переключать эти зарезервированные слои, что может быть полезно для плагинов редактора.
Чтобы упростить настройку `cull_mask` с помощью скрипта, используйте `get_cull_mask_value` и `set_cull_mask_value`.
**Примечание:** [VoxelGI](type-VoxelGI.md), SDFGI и [LightmapGI](type-LightmapGI.md) всегда будут учитывать все слои, чтобы определить, что влияет на глобальное освещение. Если это проблема, установите `GeometryInstance3D.gi_mode` на `GeometryInstance3D.GI_MODE_DISABLED` для сеток и `Light3D.light_bake_mode` на `Light3D.BAKE_DISABLED` для источников света, чтобы исключить их из глобального освещения.

<a id="entry-5560dd8988bf8b"></a>

### `current`

Тип `bool` · Запись `set_current` · Чтение `is_current` · По умолчанию `false`

Если `true`, предок [Viewport](type-Viewport.md) в данный момент использует эту камеру.
Если в сцене несколько камер, одна из них всегда будет текущей. Например, если в сцене присутствуют два узла [Camera3D](type-Camera3D.md) и только один из них является текущим, установка `current` одной камеры на `false` приведет к тому, что другая камера станет текущей.

<a id="entry-2a7f773a212121"></a>

### `doppler_tracking`

Тип `int` · Запись `set_doppler_tracking` · Чтение `get_doppler_tracking` · Перечисление `Camera3D.DopplerTracking` · По умолчанию `0`

Если не задано `DOPPLER_TRACKING_DISABLED`, эта камера будет имитировать [эффект Доплера](https://en.wikipedia.org/wiki/Doppler_effect) для объектов, изменённых с помощью определённых методов `_process`.
**Примечание:** Эффект Доплера будет слышен на [AudioStreamPlayer3D](type-AudioStreamPlayer3D.md) только в том случае, если `AudioStreamPlayer3D.doppler_tracking` не задано как `AudioStreamPlayer3D.DOPPLER_TRACKING_DISABLED`.

<a id="entry-4457d974ce6a6f"></a>

### `environment`

Тип `Environment` · Запись `set_environment` · Чтение `get_environment`

[Окружение], используемое для этой камеры.

<a id="entry-8d796d323506d6"></a>

### `far`

Тип `float` · Запись `set_far` · Чтение `get_far` · По умолчанию `4000.0`

Расстояние до дальней границы отбраковки для этой камеры относительно ее локальной оси Z. Более высокие значения позволяют камере видеть дальше, в то время как уменьшение `far` может улучшить производительность, если это приводит к частичной или полной отбраковке объектов.

<a id="entry-03923c09ee8231"></a>

### `fov`

Тип `float` · Запись `set_fov` · Чтение `get_fov` · По умолчанию `75.0`

Угол поля зрения камеры (в градусах). Применимо только в режиме перспективы. Поскольку `keep_aspect` блокирует одну ось, `fov` задает угол поля зрения другой оси.
Для справки, значение вертикального поля зрения по умолчанию (`75.0`) эквивалентно горизонтальному FOV:
- ~91,31 градуса в окне просмотра 4:3
- ~101,67 градуса в окне просмотра 16:10
- ~107,51 градуса в окне просмотра 16:9
- ~121,63 градуса в окне просмотра 21:9

<a id="entry-cb70afa9034106"></a>

### `frustum_offset`

Тип `Vector2` · Запись `set_frustum_offset` · Чтение `get_frustum_offset` · По умолчанию `Vector2(0, 0)`

Смещение фрустума (frustum) камеры. Его можно изменить со значения по умолчанию, чтобы создать эффекты «наклонного фрустума», такие как [Y-shearing](https://zdoom.org/wiki/Y-shearing).
**Примечание:** Действует только если `projection` равна `PROJECTION_FRUSTUM`.

<a id="entry-cd3641ddc26ca5"></a>

### `h_offset`

Тип `float` · Запись `set_h_offset` · Чтение `get_h_offset` · По умолчанию `0.0`

Горизонтальное (X) смещение области просмотра камеры.

<a id="entry-c87236acb4335d"></a>

### `keep_aspect`

Тип `int` · Запись `set_keep_aspect_mode` · Чтение `get_keep_aspect_mode` · Перечисление `Camera3D.KeepAspect` · По умолчанию `1`

Ось для блокировки во время настроек `fov`/`size`. Может быть либо `KEEP_WIDTH`, либо `KEEP_HEIGHT`.

<a id="entry-21d000e6974902"></a>

### `near`

Тип `float` · Запись `set_near` · Чтение `get_near` · По умолчанию `0.05`

Расстояние до ближайшей границы отбраковки для этой камеры относительно ее локальной оси Z. Более низкие значения позволяют камере видеть объекты ближе к ее началу координат, за счет более низкой точности по всему *всему* диапазону. Значения ниже значения по умолчанию могут привести к увеличению Z-борьбы.

<a id="entry-91a53a7d252ec3"></a>

### `projection`

Тип `int` · Запись `set_projection` · Чтение `get_projection` · Перечисление `Camera3D.ProjectionType` · По умолчанию `0`

Режим проекции камеры. В режиме `PROJECTION_PERSPECTIVE` расстояние Z объектов от локального пространства камеры масштабирует их воспринимаемый размер.

<a id="entry-63160582f63405"></a>

### `size`

Тип `float` · Запись `set_size` · Чтение `get_size` · По умолчанию `1.0`

Размер камеры в метрах, измеряемый как диаметр ширины или высоты, в зависимости от `keep_aspect`. Применимо только в ортогональном и усеченном режимах.

<a id="entry-503fcf9134dab5"></a>

### `v_offset`

Тип `float` · Запись `set_v_offset` · Чтение `get_v_offset` · По умолчанию `0.0`

Вертикальное (Y) смещение области просмотра камеры.

## Константы и перечисления

<a id="entry-bc1934dc9d992d"></a>

### `PROJECTION_PERSPECTIVE`

Значение `0` · Перечисление `ProjectionType`

Перспективная проекция. Объекты на экране становятся меньше по мере их удаления.

<a id="entry-147689d91b997d"></a>

### `PROJECTION_ORTHOGONAL`

Значение `1` · Перечисление `ProjectionType`

Ортогональная проекция, также известная как ортографическая проекция. Объекты остаются того же размера на экране, независимо от того, как далеко они находятся.

<a id="entry-476b64011e07d7"></a>

### `PROJECTION_FRUSTUM`

Значение `2` · Перечисление `ProjectionType`

Усеченная проекция. Этот режим позволяет настраивать `frustum_offset` для создания эффектов «наклонной усеченной пирамиды».

<a id="entry-2b7ed179d1d45f"></a>

### `KEEP_WIDTH`

Значение `0` · Перечисление `KeepAspect`

Сохраняет горизонтальное соотношение сторон; также известно как Vert-масштабирование. Обычно это лучший вариант для проектов, работающих в портретном режиме, так как более высокие соотношения сторон выиграют от более широкого вертикального FOV.

<a id="entry-9efcb5afddf963"></a>

### `KEEP_HEIGHT`

Значение `1` · Перечисление `KeepAspect`

Сохраняет вертикальное соотношение сторон; также известно как масштабирование Hor+. Обычно это лучший вариант для проектов, работающих в ландшафтном режиме, поскольку более широкие соотношения сторон автоматически выигрывают от более широкого горизонтального поля зрения (FOV).

<a id="entry-28b114f2156e5f"></a>

### `DOPPLER_TRACKING_DISABLED`

Значение `0` · Перечисление `DopplerTracking`

Отключает имитацию [эффекта Доплера](https://en.wikipedia.org/wiki/Doppler_effect) (по умолчанию).

<a id="entry-e05cdee7e46ab5"></a>

### `DOPPLER_TRACKING_IDLE_STEP`

Значение `1` · Перечисление `DopplerTracking`

Имитация [эффекта Доплера](https://en.wikipedia.org/wiki/Doppler_effect) путем отслеживания положений объектов, которые изменяются в `_process`. Изменения относительной скорости этой камеры по сравнению с этими объектами влияют на восприятие звука (изменяя `AudioStreamPlayer3D.pitch_scale` звука).

<a id="entry-80c5d67a1d7fb9"></a>

### `DOPPLER_TRACKING_PHYSICS_STEP`

Значение `2` · Перечисление `DopplerTracking`

Имитация [эффекта Доплера](https://en.wikipedia.org/wiki/Doppler_effect) путем отслеживания положений объектов, которые изменяются в `_physics_process`. Изменения относительной скорости этой камеры по сравнению с этими объектами влияют на восприятие звука (изменяя `AudioStreamPlayer3D.pitch_scale` звука).

## Дополнительные методы в дампе Windows

<a id="entry-750a7b4bf72f8d"></a>

### `set_current(enabled: bool) → void`

[camera_3d.cpp, строка 390](../source/scene/869bd5ab5246a4.html#f23)

Записывает значение свойства `current`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e747c6496ce882"></a>

### `is_current() → bool`

[camera_3d.cpp, строка 398](../source/scene/869bd5ab5246a4.html#f24)

Возвращает значение свойства `current`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b04108ef7bf40e"></a>

### `get_fov() → float`

[camera_3d.cpp, строка 713](../source/scene/869bd5ab5246a4.html#f44)

Возвращает значение свойства `fov`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a226c8041fa700"></a>

### `get_frustum_offset() → Vector2`

[camera_3d.cpp, строка 725](../source/scene/869bd5ab5246a4.html#f47)

Возвращает значение свойства `frustum_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2c5fac924f572a"></a>

### `get_size() → float`

[camera_3d.cpp, строка 717](../source/scene/869bd5ab5246a4.html#f45)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bb3cf231f41983"></a>

### `get_far() → float`

[camera_3d.cpp, строка 729](../source/scene/869bd5ab5246a4.html#f48)

Возвращает значение свойства `far`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c4c19a7c3689e7"></a>

### `get_near() → float`

[camera_3d.cpp, строка 721](../source/scene/869bd5ab5246a4.html#f46)

Возвращает значение свойства `near`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-539930a201e814"></a>

### `set_fov(fov: float) → void`

[camera_3d.cpp, строка 737](../source/scene/869bd5ab5246a4.html#f50)

Записывает значение свойства `fov`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-24f0b43e93af5d"></a>

### `set_frustum_offset(offset: Vector2) → void`

[camera_3d.cpp, строка 754](../source/scene/869bd5ab5246a4.html#f53)

Записывает значение свойства `frustum_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afa3cce166e4e1"></a>

### `set_size(size: float) → void`

[camera_3d.cpp, строка 743](../source/scene/869bd5ab5246a4.html#f51)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7ae63205a7ec6a"></a>

### `set_far(far: float) → void`

[camera_3d.cpp, строка 759](../source/scene/869bd5ab5246a4.html#f54)

Записывает значение свойства `far`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f50fb4afd1847c"></a>

### `set_near(near: float) → void`

[camera_3d.cpp, строка 749](../source/scene/869bd5ab5246a4.html#f52)

Записывает значение свойства `near`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c63cf0f3b07096"></a>

### `get_projection() → enum::Camera3D.ProjectionType`

[camera_3d.cpp, строка 733](../source/scene/869bd5ab5246a4.html#f49)

Возвращает значение свойства `projection`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53e14418fb9092"></a>

### `set_projection(mode: enum::Camera3D.ProjectionType) → void`

[camera_3d.cpp, строка 353](../source/scene/869bd5ab5246a4.html#f19)

Записывает значение свойства `projection`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0852d12d7093c5"></a>

### `set_h_offset(offset: float) → void`

[camera_3d.cpp, строка 824](../source/scene/869bd5ab5246a4.html#f64)

Записывает значение свойства `h_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2527316113fb9f"></a>

### `get_h_offset() → float`

[camera_3d.cpp, строка 829](../source/scene/869bd5ab5246a4.html#f65)

Возвращает значение свойства `h_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fa35b93610eba3"></a>

### `set_v_offset(offset: float) → void`

[camera_3d.cpp, строка 815](../source/scene/869bd5ab5246a4.html#f62)

Записывает значение свойства `v_offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5efc3dac196056"></a>

### `get_v_offset() → float`

[camera_3d.cpp, строка 820](../source/scene/869bd5ab5246a4.html#f63)

Возвращает значение свойства `v_offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35b0e2c075fce6"></a>

### `set_cull_mask(mask: int) → void`

[camera_3d.cpp, строка 764](../source/scene/869bd5ab5246a4.html#f55)

Записывает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6953e01013d012"></a>

### `get_cull_mask() → int`

[camera_3d.cpp, строка 770](../source/scene/869bd5ab5246a4.html#f56)

Возвращает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9697ae157c57e9"></a>

### `set_environment(env: Environment) → void`

[camera_3d.cpp, строка 531](../source/scene/869bd5ab5246a4.html#f32)

Записывает значение свойства `environment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd7e4be3324444"></a>

### `get_environment() → Environment`

[camera_3d.cpp, строка 541](../source/scene/869bd5ab5246a4.html#f33)

Возвращает значение свойства `environment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bafc86b0730c16"></a>

### `set_attributes(env: CameraAttributes) → void`

[camera_3d.cpp, строка 545](../source/scene/869bd5ab5246a4.html#f34)

Записывает значение свойства `attributes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a706698fd70f7"></a>

### `get_attributes() → CameraAttributes`

[camera_3d.cpp, строка 570](../source/scene/869bd5ab5246a4.html#f35)

Возвращает значение свойства `attributes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b88e16c873bc83"></a>

### `set_compositor(compositor: Compositor) → void`

[camera_3d.cpp, строка 585](../source/scene/869bd5ab5246a4.html#f37)

Записывает значение свойства `compositor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed10a8f606a5fb"></a>

### `get_compositor() → Compositor`

[camera_3d.cpp, строка 595](../source/scene/869bd5ab5246a4.html#f38)

Возвращает значение свойства `compositor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-13be9f785f8e41"></a>

### `set_keep_aspect_mode(mode: enum::Camera3D.KeepAspect) → void`

[camera_3d.cpp, строка 599](../source/scene/869bd5ab5246a4.html#f39)

Записывает значение свойства `keep_aspect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b0436d6b483641"></a>

### `get_keep_aspect_mode() → enum::Camera3D.KeepAspect`

[camera_3d.cpp, строка 606](../source/scene/869bd5ab5246a4.html#f40)

Возвращает значение свойства `keep_aspect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ee9a89e0af6b2c"></a>

### `set_doppler_tracking(mode: enum::Camera3D.DopplerTracking) → void`

[camera_3d.cpp, строка 610](../source/scene/869bd5ab5246a4.html#f41)

Записывает значение свойства `doppler_tracking`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6ecad9c7315718"></a>

### `get_doppler_tracking() → enum::Camera3D.DopplerTracking`

[camera_3d.cpp, строка 625](../source/scene/869bd5ab5246a4.html#f42)

Возвращает значение свойства `doppler_tracking`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/camera_3d.cpp](../source/scene/869bd5ab5246a4.html)
