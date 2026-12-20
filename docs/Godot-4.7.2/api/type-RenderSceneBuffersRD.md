# RenderSceneBuffersRD

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RenderSceneBuffers](type-RenderSceneBuffers.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderSceneBuffersRD.xml)

Реализация буфера рендеринга сцены для рендереров на основе RenderingDevice.

Этот объект управляет всеми буферами 3D-рендеринга для рендереров, использующих устройства рендеринга. Экземпляр этого объекта создается для каждого видового окна, в котором включен 3D-рендеринг. См. также [RenderSceneBuffers](type-RenderSceneBuffers.md).
Все буферы организованы в **контексты**. Контекст по умолчанию называется **render_buffers** и может содержать, помимо прочего, буфер цвета, буфер глубины, буферы скорости, карту плотности VRS и варианты MSAA этих буферов.
Существование буферов гарантируется только во время рендеринга видового окна.
**Примечание:** Это внутренний объект сервера рендеринга. Не создавайте экземпляр этого класса из скрипта.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e839b54ab2502d"></a>

### `clear_context(context: StringName) → void`

[render_scene_buffers_rd.cpp, строка 495](../source/servers/c03f5b8b995bb5.html#f27)

Освобождает все буферы, связанные с этим контекстом.

<a id="entry-bcc953591c49f1"></a>

### `create_texture(context: StringName, name: StringName, data_format: int, usage_bits: int, texture_samples: int, size: Vector2i, layers: int, mipmaps: int, unique: bool, discardable: bool) → RID`

[render_scene_buffers_rd.cpp, строка 292](../source/servers/c03f5b8b995bb5.html#f15)

Аргумент `data_format` · Перечисление `RenderingDevice.DataFormat`

Аргумент `texture_samples` · Перечисление `RenderingDevice.TextureSamples`

Создать новую текстуру с заданным определением и кэшировать ее под заданным именем. Возвращает существующую текстуру, если она уже существует.

<a id="entry-1dcd853bb3f817"></a>

### `create_texture_from_format(context: StringName, name: StringName, format: RDTextureFormat, view: RDTextureView, unique: bool) → RID`

[render_scene_buffers_rd.cpp, строка 328](../source/servers/c03f5b8b995bb5.html#f17)

Создать новую текстуру, используя заданный формат, просмотреть и кэшировать ее под заданным именем. Возвращает существующую текстуру, если она уже существует.

<a id="entry-ae6f0754e5229f"></a>

### `create_texture_view(context: StringName, name: StringName, view_name: StringName, view: RDTextureView) → RID`

[render_scene_buffers_rd.cpp, строка 363](../source/servers/c03f5b8b995bb5.html#f19)

Создать новый вид текстуры для существующей текстуры и кэшировать его под заданным `view_name`. Возвращает существующий вид текстуры, если он уже существует. Выдает ошибку, если исходная текстура не существует.

<a id="entry-7fae0a78c99306"></a>

### `get_color_layer(layer: int, msaa: bool = false) → RID`

Возвращает указанный слой из цветовой текстуры, в которую мы визуализируем 3D-контент.
Если `msaa` равен `true` и включен MSAA, возвращается вариант MSAA буфера.

<a id="entry-97a3d57fe62c32"></a>

### `get_color_texture(msaa: bool = false) → RID`

Возвращает цветовую текстуру, в которую мы визуализируем 3D-контент. Если используется multiview, это будет массив текстур со всеми представлениями.
Если `msaa` равен `true` и включен MSAA, возвращается вариант MSAA буфера.

<a id="entry-15a35187ad43bc"></a>

### `get_depth_layer(layer: int, msaa: bool = false) → RID`

Возвращает указанный слой из текстуры глубины, в которую мы визуализируем 3D-контент.
Если `msaa` равен `true` и включен MSAA, возвращается вариант MSAA буфера.

<a id="entry-1093d052baf068"></a>

### `get_depth_texture(msaa: bool = false) → RID`

[render_scene_buffers_rd.cpp, строка 619](../source/servers/c03f5b8b995bb5.html#f33) · [render_scene_buffers_rd.cpp, строка 634](../source/servers/c03f5b8b995bb5.html#f34)

Возвращает текстуру глубины, в которую мы визуализируем 3D-контент. Если используется multiview, это будет массив текстур со всеми представлениями.
Если `msaa` равен `true` и включен MSAA, возвращается вариант MSAA буфера.

<a id="entry-e6efa3125a3ceb"></a>

### `get_fsr_sharpness() → float`

[render_scene_buffers_rd.h, строка 242](../source/servers/301a229b563b07.html#f25)

Модификаторы `const`

Возвращает значение резкости FSR, используемое при рендеринге 3D-контента (если `get_scaling_3d_mode` является режимом FSR).

<a id="entry-c233eeb8caeb75"></a>

### `get_internal_size() → Vector2i`

[render_scene_buffers_rd.h, строка 239](../source/servers/301a229b563b07.html#f22)

Модификаторы `const`

Возвращает внутренний размер буфера рендеринга (размер до масштабирования), с которым по умолчанию создаются текстуры.

<a id="entry-8aeb6f474b0cde"></a>

### `get_msaa_3d() → int`

[render_scene_buffers_rd.h, строка 243](../source/servers/301a229b563b07.html#f26)

Модификаторы `const`

Перечисление результата `RenderingServer.ViewportMSAA`

Возвращает примененный режим 3D MSAA для данного окна просмотра.

<a id="entry-d982835998a659"></a>

### `get_render_target() → RID`

[render_scene_buffers_rd.h, строка 237](../source/servers/301a229b563b07.html#f20)

Модификаторы `const`

Возвращает цель рендеринга, связанную с этим объектом буферов.

<a id="entry-f1aa37fc9aba70"></a>

### `get_scaling_3d_mode() → int`

[render_scene_buffers_rd.h, строка 241](../source/servers/301a229b563b07.html#f24)

Модификаторы `const`

Перечисление результата `RenderingServer.ViewportScaling3DMode`

Возвращает режим масштабирования, используемый для масштабирования.

<a id="entry-87e610d1842fff"></a>

### `get_screen_space_aa() → int`

[render_scene_buffers_rd.h, строка 245](../source/servers/301a229b563b07.html#f28)

Модификаторы `const`

Перечисление результата `RenderingServer.ViewportScreenSpaceAA`

Возвращает примененный метод сглаживания экранного пространства.

<a id="entry-848ee2edf76606"></a>

### `get_target_size() → Vector2i`

[render_scene_buffers_rd.h, строка 240](../source/servers/301a229b563b07.html#f23)

Модификаторы `const`

Возвращает целевой размер буфера рендеринга (размер после масштабирования).

<a id="entry-aae382d1ff5e5e"></a>

### `get_texture(context: StringName, name: StringName) → RID`

[render_scene_buffers_rd.cpp, строка 391](../source/servers/c03f5b8b995bb5.html#f20)

Модификаторы `const`

Возвращает кэшированную текстуру с этим именем.

<a id="entry-6b4712a6693645"></a>

### `get_texture_format(context: StringName, name: StringName) → RDTextureFormat`

[render_scene_buffers_rd.cpp, строка 417](../source/servers/c03f5b8b995bb5.html#f23)

Модификаторы `const`

Возвращает информацию о формате текстуры, с помощью которой была создана кэшированная текстура.

<a id="entry-59ebbb52859218"></a>

### `get_texture_samples() → int`

[render_scene_buffers_rd.h, строка 244](../source/servers/301a229b563b07.html#f27)

Модификаторы `const`

Перечисление результата `RenderingDevice.TextureSamples`

Возвращает количество использованных выборок MSAA.

<a id="entry-51c2d9f85fb479"></a>

### `get_texture_slice(context: StringName, name: StringName, layer: int, mipmap: int, layers: int, mipmaps: int) → RID`

[render_scene_buffers_rd.cpp, строка 425](../source/servers/c03f5b8b995bb5.html#f24)

Возвращает определенный фрагмент (слой или MIP-карту) для кэшированной текстуры.

<a id="entry-27e395d0e390cb"></a>

### `get_texture_slice_size(context: StringName, name: StringName, mipmap: int) → Vector2i`

[render_scene_buffers_rd.cpp, строка 480](../source/servers/c03f5b8b995bb5.html#f26)

Возвращает размер текстуры заданного фрагмента кэшированной текстуры.

<a id="entry-a445e6a286eb36"></a>

### `get_texture_slice_view(context: StringName, name: StringName, layer: int, mipmap: int, layers: int, mipmaps: int, view: RDTextureView) → RID`

[render_scene_buffers_rd.cpp, строка 429](../source/servers/c03f5b8b995bb5.html#f25)

Возвращает определенный вид среза (слоя или MIP-карты) для кэшированной текстуры.

<a id="entry-4fe860237e4c4a"></a>

### `get_use_debanding() → bool`

[render_scene_buffers_rd.h, строка 247](../source/servers/301a229b563b07.html#f30)

Модификаторы `const`

Возвращает `true`, если отключение полос включено.

<a id="entry-c7b6d97af8478d"></a>

### `get_use_taa() → bool`

[render_scene_buffers_rd.h, строка 246](../source/servers/301a229b563b07.html#f29)

Модификаторы `const`

Возвращает `true`, если TAA включен.

<a id="entry-7b3085537963d7"></a>

### `get_velocity_layer(layer: int, msaa: bool = false) → RID`

Возвращает указанный слой из текстуры скорости, в которую мы визуализируем 3D-контент.

<a id="entry-f7769bd521ccaa"></a>

### `get_velocity_texture(msaa: bool = false) → RID`

Возвращает текстуру скорости, в которую мы визуализируем 3D-контент. Если используется multiview, это будет массив текстур со всеми представлениями.
Если `msaa` равен **true** и включен MSAA, возвращается вариант MSAA буфера.

<a id="entry-827a730cb977af"></a>

### `get_view_count() → int`

[render_scene_buffers_rd.h, строка 238](../source/servers/301a229b563b07.html#f21)

Модификаторы `const`

Возвращает количество просмотров для соответствующего окна просмотра.

<a id="entry-e33ff49fc3d76f"></a>

### `has_texture(context: StringName, name: StringName) → bool`

[render_scene_buffers_rd.cpp, строка 286](../source/servers/c03f5b8b995bb5.html#f14)

Модификаторы `const`

Возвращает `true`, если для этого имени существует кэшированная текстура.

## Реализация в исходниках

- [servers/rendering/renderer_rd/storage_rd/render_scene_buffers_rd.compat.inc](../source/servers/4c9b89d2095367.html)
- [servers/rendering/renderer_rd/storage_rd/render_scene_buffers_rd.cpp](../source/servers/c03f5b8b995bb5.html)
- [servers/rendering/renderer_rd/storage_rd/render_scene_buffers_rd.h](../source/servers/301a229b563b07.html)
