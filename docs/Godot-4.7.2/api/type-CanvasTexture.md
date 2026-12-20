# CanvasTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CanvasTexture.xml)

Текстура с дополнительными картами нормалей и отражений для использования в 2D-рендеринге.

[CanvasTexture](type-CanvasTexture.md) — это альтернатива [ImageTexture](type-ImageTexture.md) для 2D-рендеринга. Она позволяет использовать карты нормалей и карты отражений в любом узле, который наследует от [CanvasItem](type-CanvasItem.md). [CanvasTexture](type-CanvasTexture.md) также позволяет переопределять фильтр текстуры и режим повторения независимо от свойств узла (или настроек проекта).
**Примечание:** [CanvasTexture](type-CanvasTexture.md) нельзя использовать в 3D. Она не будет отображаться правильно при применении к любому [VisualInstance3D](type-VisualInstance3D.md), например [Sprite3D](type-Sprite3D.md) или [Decal](type-Decal.md). Для физически обоснованных материалов в 3D используйте вместо этого [BaseMaterial3D](type-BaseMaterial3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [2D Lights and Shadows](../manual/tutorials/2d/2d_lights_and_shadows.html)

## Свойства

<a id="entry-0a623da550e43d"></a>

### `diffuse_texture`

Тип `Texture2D` · Запись `set_diffuse_texture` · Чтение `get_diffuse_texture`

Диффузная (цветная) текстура для использования. Это основная текстура, которую вы хотите установить в большинстве случаев.

<a id="entry-7ba4ae3196ff4b"></a>

### `normal_texture`

Тип `Texture2D` · Запись `set_normal_texture` · Чтение `get_normal_texture`

Текстура карты нормалей для использования. Имеет видимый эффект, только если [Light2D](type-Light2D.md)s влияют на эту [CanvasTexture](type-CanvasTexture.md).
**Примечание:** Godot ожидает, что карта нормалей будет использовать координаты X+, Y+ и Z+. См. [эту страницу](http://wiki.polycount.com/wiki/Normal_Map_Technical_Details#Common_Swizzle_Coordinates) для сравнения координат карты нормалей, ожидаемых популярными движками.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для CanvasTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-536a9329815cb3"></a>

### `specular_color`

Тип `Color` · Запись `set_specular_color` · Чтение `get_specular_color` · По умолчанию `Color(1, 1, 1, 1)`

Множитель для цветов зеркального отражения. Цвет [Light2D](type-Light2D.md) также учитывается при определении цвета отражения. Имеет видимый эффект только в том случае, если [Light2D](type-Light2D.md) влияют на эту [CanvasTexture](type-CanvasTexture.md).

<a id="entry-0ae770bc3bb885"></a>

### `specular_shininess`

Тип `float` · Запись `set_specular_shininess` · Чтение `get_specular_shininess` · По умолчанию `1.0`

Зеркальный показатель для зеркальных отражений [Light2D](type-Light2D.md). Более высокие значения приводят к более глянцевому/"мокрому" виду, при этом отражения становятся более локализованными и менее заметными в целом. Значение по умолчанию `1.0` полностью отключает зеркальные отражения. Оказывает видимый эффект, только если [Light2D](type-Light2D.md) влияют на эту [CanvasTexture](type-CanvasTexture.md).

<a id="entry-d0296c4c308ddd"></a>

### `specular_texture`

Тип `Texture2D` · Запись `set_specular_texture` · Чтение `get_specular_texture`

Карта отражений, используемая для зеркальных отражений [Light2D](type-Light2D.md). Это должна быть текстура в оттенках серого или цветная, с более яркими областями, дающими более высокое значение `specular_shininess`. Использование цветной `specular_texture` позволяет управлять зеркальным блеском на основе каждого канала. Имеет видимый эффект, только если [Light2D](type-Light2D.md) влияют на эту [CanvasTexture](type-CanvasTexture.md).

<a id="entry-7c982369afb62a"></a>

### `texture_filter`

Тип `int` · Запись `set_texture_filter` · Чтение `get_texture_filter` · Перечисление `CanvasItem.TextureFilter` · По умолчанию `0`

Режим фильтрации текстуры, используемый при рисовании [CanvasTexture](type-CanvasTexture.md).

<a id="entry-f8fe227b6a1cd5"></a>

### `texture_repeat`

Тип `int` · Запись `set_texture_repeat` · Чтение `get_texture_repeat` · Перечисление `CanvasItem.TextureRepeat` · По умолчанию `0`

Режим повторения текстуры, используемый при рисовании [CanvasTexture](type-CanvasTexture.md).

## Дополнительные методы в дампе Windows

<a id="entry-541490343e9765"></a>

### `set_diffuse_texture(texture: Texture2D) → void`

[canvas_item.cpp, строка 1915](../source/scene/94f921843b8e64.html#f142)

Записывает значение свойства `diffuse_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc52b22e2fc8b1"></a>

### `get_diffuse_texture() → Texture2D`

[canvas_item.cpp, строка 1926](../source/scene/94f921843b8e64.html#f143)

Возвращает значение свойства `diffuse_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3dc4321a85fbe"></a>

### `set_normal_texture(texture: Texture2D) → void`

[canvas_item.cpp, строка 1930](../source/scene/94f921843b8e64.html#f144)

Записывает значение свойства `normal_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-95b872e16c1167"></a>

### `get_normal_texture() → Texture2D`

[canvas_item.cpp, строка 1940](../source/scene/94f921843b8e64.html#f145)

Возвращает значение свойства `normal_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2a20c0032541c8"></a>

### `set_specular_texture(texture: Texture2D) → void`

[canvas_item.cpp, строка 1944](../source/scene/94f921843b8e64.html#f146)

Записывает значение свойства `specular_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3df0f7ad83ec0"></a>

### `get_specular_texture() → Texture2D`

[canvas_item.cpp, строка 1955](../source/scene/94f921843b8e64.html#f147)

Возвращает значение свойства `specular_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9c990fab597570"></a>

### `set_specular_color(color: Color) → void`

[canvas_item.cpp, строка 1959](../source/scene/94f921843b8e64.html#f148)

Записывает значение свойства `specular_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f3354a5cca3d4e"></a>

### `get_specular_color() → Color`

[canvas_item.cpp, строка 1968](../source/scene/94f921843b8e64.html#f149)

Возвращает значение свойства `specular_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4530cb80774154"></a>

### `set_specular_shininess(shininess: float) → void`

[canvas_item.cpp, строка 1972](../source/scene/94f921843b8e64.html#f150)

Записывает значение свойства `specular_shininess`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ecaa5e7767578"></a>

### `get_specular_shininess() → float`

[canvas_item.cpp, строка 1981](../source/scene/94f921843b8e64.html#f151)

Возвращает значение свойства `specular_shininess`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d48a962b204686"></a>

### `set_texture_filter(filter: enum::CanvasItem.TextureFilter) → void`

[canvas_item.cpp, строка 1985](../source/scene/94f921843b8e64.html#f152)

Записывает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b65e4a1a62f98e"></a>

### `get_texture_filter() → enum::CanvasItem.TextureFilter`

[canvas_item.cpp, строка 1993](../source/scene/94f921843b8e64.html#f153)

Возвращает значение свойства `texture_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c07ecd09adf04"></a>

### `set_texture_repeat(repeat: enum::CanvasItem.TextureRepeat) → void`

[canvas_item.cpp, строка 1997](../source/scene/94f921843b8e64.html#f154)

Записывает значение свойства `texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7da8a781b019ad"></a>

### `get_texture_repeat() → enum::CanvasItem.TextureRepeat`

[canvas_item.cpp, строка 2005](../source/scene/94f921843b8e64.html#f155)

Возвращает значение свойства `texture_repeat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/main/canvas_item.cpp](../source/scene/94f921843b8e64.html)
