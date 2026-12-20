# RenderSceneBuffersConfiguration

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderSceneBuffersConfiguration.xml)

Объект конфигурации, используемый для настройки объекта [RenderSceneBuffers](type-RenderSceneBuffers.md).

Этот объект конфигурации создается и заполняется движком рендеринга при изменении области просмотра и используется для (пере)настройки объекта [RenderSceneBuffers](type-RenderSceneBuffers.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-40e4e8073e01c7"></a>

### `anisotropic_filtering_level`

Тип `int` · Запись `set_anisotropic_filtering_level` · Чтение `get_anisotropic_filtering_level` · Перечисление `RenderingServer.ViewportAnisotropicFiltering` · По умолчанию `2`

Уровень анизотропного фильтра.

<a id="entry-96f138ecb35f0f"></a>

### `fsr_sharpness`

Тип `float` · Запись `set_fsr_sharpness` · Чтение `get_fsr_sharpness` · По умолчанию `0.0`

Резкость FSR применима, если используется масштабирование FSR.

<a id="entry-3e18daf6bc1cf2"></a>

### `internal_size`

Тип `Vector2i` · Запись `set_internal_size` · Чтение `get_internal_size` · По умолчанию `Vector2i(0, 0)`

Размер буфера 3D-рендеринга, используемого для рендеринга.

<a id="entry-8fab3049566115"></a>

### `msaa_3d`

Тип `int` · Запись `set_msaa_3d` · Чтение `get_msaa_3d` · Перечисление `RenderingServer.ViewportMSAA` · По умолчанию `0`

Режим MSAA, который мы используем для 3D-рендеринга.

<a id="entry-8f07fe49e4a1b1"></a>

### `render_target`

Тип `RID` · Запись `set_render_target` · Чтение `get_render_target` · По умолчанию `RID()`

Цель рендеринга, связанная с этим буфером.

<a id="entry-27ad9a72cc31b0"></a>

### `scaling_3d_mode`

Тип `int` · Запись `set_scaling_3d_mode` · Чтение `get_scaling_3d_mode` · Перечисление `RenderingServer.ViewportScaling3DMode` · По умолчанию `255`

Запрошенный режим масштабирования, с помощью которого мы увеличиваем/уменьшаем масштаб, если `internal_size` и `target_size` не равны.

<a id="entry-cc71f560c3f67f"></a>

### `screen_space_aa`

Тип `int` · Запись `set_screen_space_aa` · Чтение `get_screen_space_aa` · Перечисление `RenderingServer.ViewportScreenSpaceAA` · По умолчанию `0`

Запрошенное экранное пространство AA применяется при постобработке.

<a id="entry-cfe49973036752"></a>

### `target_size`

Тип `Vector2i` · Запись `set_target_size` · Чтение `get_target_size` · По умолчанию `Vector2i(0, 0)`

Целевой (увеличенный) размер, если используется масштабирование.

<a id="entry-1ea506851ba75c"></a>

### `texture_mipmap_bias`

Тип `float` · Запись `set_texture_mipmap_bias` · Чтение `get_texture_mipmap_bias` · По умолчанию `0.0`

Смещение применяется к мипмапам.
**Примечание:** Это свойство поддерживается только в рендерерах Forward+ и Mobile, а не в режиме совместимости. В режиме совместимости это свойство всегда обрабатывается так, как если бы оно было установлено на `0.0`.

<a id="entry-3bf722ef561473"></a>

### `view_count`

Тип `int` · Запись `set_view_count` · Чтение `get_view_count` · По умолчанию `1`

Количество просмотров, которые мы обрабатываем.

## Дополнительные методы в дампе Windows

<a id="entry-40f8a75ae19331"></a>

### `get_render_target() → RID`

[render_scene_buffers.h, строка 60](../source/servers/e037eef348a7bf.html#f0)

Возвращает значение свойства `render_target`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c0d2d8c05c3c23"></a>

### `set_render_target(render_target: RID) → void`

[render_scene_buffers.h, строка 61](../source/servers/e037eef348a7bf.html#f1)

Записывает значение свойства `render_target`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-06c03c4b3bc054"></a>

### `get_internal_size() → Vector2i`

[render_scene_buffers.h, строка 63](../source/servers/e037eef348a7bf.html#f2)

Возвращает значение свойства `internal_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d0e001b53ab27"></a>

### `set_internal_size(internal_size: Vector2i) → void`

[render_scene_buffers.h, строка 64](../source/servers/e037eef348a7bf.html#f3)

Записывает значение свойства `internal_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b418f0024ad80f"></a>

### `get_target_size() → Vector2i`

[render_scene_buffers.h, строка 66](../source/servers/e037eef348a7bf.html#f4)

Возвращает значение свойства `target_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7a9d5020d92a83"></a>

### `set_target_size(target_size: Vector2i) → void`

[render_scene_buffers.h, строка 67](../source/servers/e037eef348a7bf.html#f5)

Записывает значение свойства `target_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-56f0bab8a9292b"></a>

### `get_view_count() → int`

[render_scene_buffers.h, строка 69](../source/servers/e037eef348a7bf.html#f6)

Возвращает значение свойства `view_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05df611c5c533b"></a>

### `set_view_count(view_count: int) → void`

[render_scene_buffers.h, строка 70](../source/servers/e037eef348a7bf.html#f7)

Записывает значение свойства `view_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a7a86e235ccfc"></a>

### `get_scaling_3d_mode() → enum::RenderingServer.ViewportScaling3DMode`

[render_scene_buffers.h, строка 72](../source/servers/e037eef348a7bf.html#f8)

Возвращает значение свойства `scaling_3d_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f0303fbd4bdd4"></a>

### `set_scaling_3d_mode(scaling_3d_mode: enum::RenderingServer.ViewportScaling3DMode) → void`

[render_scene_buffers.h, строка 73](../source/servers/e037eef348a7bf.html#f9)

Записывает значение свойства `scaling_3d_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e5220cf3a66360"></a>

### `get_msaa_3d() → enum::RenderingServer.ViewportMSAA`

[render_scene_buffers.h, строка 75](../source/servers/e037eef348a7bf.html#f10)

Возвращает значение свойства `msaa_3d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8565c9124d9442"></a>

### `set_msaa_3d(msaa_3d: enum::RenderingServer.ViewportMSAA) → void`

[render_scene_buffers.h, строка 76](../source/servers/e037eef348a7bf.html#f11)

Записывает значение свойства `msaa_3d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2624b60d7162a0"></a>

### `get_screen_space_aa() → enum::RenderingServer.ViewportScreenSpaceAA`

[render_scene_buffers.h, строка 78](../source/servers/e037eef348a7bf.html#f12)

Возвращает значение свойства `screen_space_aa`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f179208165895d"></a>

### `set_screen_space_aa(screen_space_aa: enum::RenderingServer.ViewportScreenSpaceAA) → void`

[render_scene_buffers.h, строка 79](../source/servers/e037eef348a7bf.html#f13)

Записывает значение свойства `screen_space_aa`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94bf138a7b5bb7"></a>

### `get_fsr_sharpness() → float`

[render_scene_buffers.h, строка 81](../source/servers/e037eef348a7bf.html#f14)

Возвращает значение свойства `fsr_sharpness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a8d2d466c1cc64"></a>

### `set_fsr_sharpness(fsr_sharpness: float) → void`

[render_scene_buffers.h, строка 82](../source/servers/e037eef348a7bf.html#f15)

Записывает значение свойства `fsr_sharpness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8367d1e9076d66"></a>

### `get_texture_mipmap_bias() → float`

[render_scene_buffers.h, строка 84](../source/servers/e037eef348a7bf.html#f16)

Возвращает значение свойства `texture_mipmap_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94fcef1a114ab9"></a>

### `set_texture_mipmap_bias(texture_mipmap_bias: float) → void`

[render_scene_buffers.h, строка 85](../source/servers/e037eef348a7bf.html#f17)

Записывает значение свойства `texture_mipmap_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6aa2609f0e6153"></a>

### `get_anisotropic_filtering_level() → enum::RenderingServer.ViewportAnisotropicFiltering`

[render_scene_buffers.h, строка 87](../source/servers/e037eef348a7bf.html#f18)

Возвращает значение свойства `anisotropic_filtering_level`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b5b64c1d25e6b7"></a>

### `set_anisotropic_filtering_level(anisotropic_filtering_level: enum::RenderingServer.ViewportAnisotropicFiltering) → void`

[render_scene_buffers.h, строка 88](../source/servers/e037eef348a7bf.html#f19)

Записывает значение свойства `anisotropic_filtering_level`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/rendering/storage/render_scene_buffers.cpp](../source/servers/4760a93f74865b.html)
- [servers/rendering/storage/render_scene_buffers.h](../source/servers/e037eef348a7bf.html)
