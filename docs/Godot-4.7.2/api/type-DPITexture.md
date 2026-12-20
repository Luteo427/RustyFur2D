# DPITexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/DPITexture.xml)

Автоматически масштабируемая [Texture2D](type-Texture2D.md) на основе изображения SVG.

Автоматически масштабируемая [Texture2D](type-Texture2D.md) на основе изображения SVG. [DPITexture](type-DPITexture.md) используются для автоматической перерастеризации значков и других элементов темы пользовательского интерфейса на основе текстур в соответствии с масштабом области просмотра и передискретизацией шрифтов. См. также `ProjectSettings.display/window/stretch/mode` (режим "canvas_items") и `Viewport.oversampling_override`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-b8098ec4abb528"></a>

### `create_from_string(source: String, scale: float = 1.0, saturation: float = 1.0, color_map: Dictionary = {}) → DPITexture`

[dpi_texture.cpp, строка 84](../source/scene/790188c7c3f78c.html#f2)

Модификаторы `static`

Создает новый [DPITexture](type-DPITexture.md) и инициализирует его, выделяя и устанавливая данные SVG в `source`.

<a id="entry-b63d833144b53d"></a>

### `get_scaled_rid() → RID`

[dpi_texture.cpp, строка 309](../source/scene/790188c7c3f78c.html#f25)

Модификаторы `const`

Возвращает [RID](type-RID.md) текстуры, растеризированной для соответствия избыточной выборке текущего нарисованного элемента холста.

<a id="entry-3e573046908992"></a>

### `get_source() → String`

[dpi_texture.cpp, строка 102](../source/scene/790188c7c3f78c.html#f4)

Модификаторы `const`

Возвращает исходный код этой SVG-текстуры.

<a id="entry-e1de7b9a657c78"></a>

### `set_size_override(size: Vector2i) → void`

[dpi_texture.cpp, строка 358](../source/scene/790188c7c3f78c.html#f30)

Изменяет размер текстуры до указанных размеров.

<a id="entry-6bb81544ae2b8a"></a>

### `set_source(source: String) → void`

[dpi_texture.cpp, строка 94](../source/scene/790188c7c3f78c.html#f3)

Задает исходный код этой SVG-текстуры.

## Свойства

<a id="entry-21e16af52e7229"></a>

### `base_scale`

Тип `float` · Запись `set_base_scale` · Чтение `get_base_scale` · По умолчанию `1.0`

Масштаб текстуры. `1.0` — исходный размер SVG. Более высокие значения приводят к увеличению размера изображения.

<a id="entry-410466ebd5a997"></a>

### `color_map`

Тип `Dictionary` · Запись `set_color_map` · Чтение `get_color_map` · По умолчанию `{}`

Если установлено, переназначает цвета текстуры в соответствии с картой [Color](type-Color.md)-[Color](type-Color.md).

<a id="entry-cf20acfdc92247"></a>

### `fix_alpha_border`

Тип `bool` · Запись `set_fix_alpha_border` · Чтение `get_fix_alpha_border` · По умолчанию `false`

Если `true`, пиксели одного и того же окружающего цвета переходят из прозрачных областей в непрозрачные. Для текстур, отображаемых с помощью билинейной фильтрации, это помогает уменьшить эффект контура при экспорте изображений из графического редактора.

<a id="entry-b6f22f62cca907"></a>

### `premult_alpha`

Тип `bool` · Запись `set_premult_alpha` · Чтение `get_premult_alpha` · По умолчанию `false`

Альтернативой исправлению затемненных границ с помощью `fix_alpha_border` является использование предварительно умноженного альфа-канала. Включив эту опцию, текстура будет преобразована в этот формат. Для корректного отображения текстуры с предварительно умноженным альфа-каналом требуются определенные материалы:
- В 2D необходимо создать и настроить [CanvasItemMaterial](type-CanvasItemMaterial.md) для использования режима смешивания `CanvasItemMaterial.BLEND_MODE_PREMULT_ALPHA` для [CanvasItem](type-CanvasItem.md), использующих эту текстуру. В пользовательских шейдерах `canvas_item` следует использовать `render_mode blend_premul_alpha;`.
- В 3D необходимо создать и настроить [BaseMaterial3D](type-BaseMaterial3D.md) для использования режима смешивания `BaseMaterial3D.BLEND_MODE_PREMULT_ALPHA` для материалов, использующих эту текстуру. В пользовательских `spatial` шейдерах следует использовать параметр `render_mode blend_premul_alpha;`.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для DPITexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-bf0973fb712895"></a>

### `saturation`

Тип `float` · Запись `set_saturation` · Чтение `get_saturation` · По умолчанию `1.0`

Переопределяет насыщенность текстуры.

## Дополнительные методы в дампе Windows

<a id="entry-261913206491bb"></a>

### `set_fix_alpha_border(fix_alpha_border: bool) → void`

[dpi_texture.cpp, строка 106](../source/scene/790188c7c3f78c.html#f5)

Записывает значение свойства `fix_alpha_border`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e3a40262f66d2"></a>

### `get_fix_alpha_border() → bool`

[dpi_texture.cpp, строка 114](../source/scene/790188c7c3f78c.html#f6)

Возвращает значение свойства `fix_alpha_border`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a0cd8b41d2a4af"></a>

### `set_premult_alpha(premult_alpha: bool) → void`

[dpi_texture.cpp, строка 118](../source/scene/790188c7c3f78c.html#f7)

Записывает значение свойства `premult_alpha`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b11f030e009f38"></a>

### `get_premult_alpha() → bool`

[dpi_texture.cpp, строка 126](../source/scene/790188c7c3f78c.html#f8)

Возвращает значение свойства `premult_alpha`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eb831bfbdfbf08"></a>

### `set_base_scale(base_scale: float) → void`

[dpi_texture.cpp, строка 130](../source/scene/790188c7c3f78c.html#f9)

Записывает значение свойства `base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-869613f95fd350"></a>

### `get_base_scale() → float`

[dpi_texture.cpp, строка 140](../source/scene/790188c7c3f78c.html#f10)

Возвращает значение свойства `base_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a2f576fcc646ca"></a>

### `set_saturation(saturation: float) → void`

[dpi_texture.cpp, строка 144](../source/scene/790188c7c3f78c.html#f11)

Записывает значение свойства `saturation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-86dccc6240064d"></a>

### `get_saturation() → float`

[dpi_texture.cpp, строка 153](../source/scene/790188c7c3f78c.html#f12)

Возвращает значение свойства `saturation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cbb07256a69a61"></a>

### `set_color_map(color_map: Dictionary) → void`

[dpi_texture.cpp, строка 157](../source/scene/790188c7c3f78c.html#f13)

Записывает значение свойства `color_map`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-91d28699646677"></a>

### `get_color_map() → Dictionary`

[dpi_texture.cpp, строка 169](../source/scene/790188c7c3f78c.html#f14)

Возвращает значение свойства `color_map`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/dpi_texture.cpp](../source/scene/790188c7c3f78c.html)
