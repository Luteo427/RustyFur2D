# PanoramaSkyMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PanoramaSkyMaterial.xml)

Материал, который придает [Sky](type-Sky.md) особую текстуру, обычно это панорама HDR.

Ресурс, на который ссылается [Sky](type-Sky.md), который используется для рисования фона. [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md) функционирует аналогично скайбоксам в других движках, за исключением того, что он использует равнопрямоугольную карту неба вместо [Cubemap](type-Cubemap.md).
Использование HDR-панорамы настоятельно рекомендуется для точных высококачественных отражений. Godot поддерживает форматы изображений Radiance HDR (`.hdr`) и OpenEXR (`.exr`) для этой цели.
Вы можете использовать [этот инструмент](https://danilw.github.io/GLSL-howto/cubemap_to_panorama_js/cubemap_to_panorama.html) для преобразования кубической карты в равнопрямоугольную карту неба.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-f61b0d554cad43"></a>

### `energy_multiplier`

Тип `float` · Запись `set_energy_multiplier` · Чтение `get_energy_multiplier` · По умолчанию `1.0`

Множитель общей яркости неба. Более высокие значения дают более яркое небо.

<a id="entry-35314c4798f8e3"></a>

### `filter`

Тип `bool` · Запись `set_filtering_enabled` · Чтение `is_filtering_enabled` · По умолчанию `true`

Логическое значение, определяющее, следует ли фильтровать текстуру фона.

<a id="entry-f442c26158ac72"></a>

### `panorama`

Тип `Texture2D` · Запись `set_panorama` · Чтение `get_panorama`

[Texture2D](type-Texture2D.md) для применения к [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md).

## Дополнительные методы в дампе Windows

<a id="entry-42e6acf4f33fa7"></a>

### `set_panorama(texture: Texture2D) → void`

[sky_material.cpp, строка 410](../source/scene/45cab102fb2fff.html#f38)

Записывает значение свойства `panorama`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff87a762788782"></a>

### `get_panorama() → Texture2D`

[sky_material.cpp, строка 419](../source/scene/45cab102fb2fff.html#f39)

Возвращает значение свойства `panorama`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c7ed8ac246f287"></a>

### `set_filtering_enabled(enabled: bool) → void`

[sky_material.cpp, строка 423](../source/scene/45cab102fb2fff.html#f40)

Записывает значение свойства `filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c59c1ebc866408"></a>

### `is_filtering_enabled() → bool`

[sky_material.cpp, строка 433](../source/scene/45cab102fb2fff.html#f41)

Возвращает значение свойства `filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85c9a87d2efa93"></a>

### `set_energy_multiplier(multiplier: float) → void`

[sky_material.cpp, строка 437](../source/scene/45cab102fb2fff.html#f42)

Записывает значение свойства `energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78b6ee79d422cb"></a>

### `get_energy_multiplier() → float`

[sky_material.cpp, строка 442](../source/scene/45cab102fb2fff.html#f43)

Возвращает значение свойства `energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/sky_material.cpp](../source/scene/45cab102fb2fff.html)
