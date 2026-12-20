# GLTFTextureSampler

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFTextureSampler.xml)

Представляет собой сэмплер текстуры glTF

Представляет сэмплер текстуры, как определено базовой спецификацией glTF. Сэмплеры текстуры в glTF указывают, как сэмплировать данные из базового изображения текстуры при рендеринге текстуры на объекте.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Свойства

<a id="entry-f703273e26d0ac"></a>

### `mag_filter`

Тип `int` · Запись `set_mag_filter` · Чтение `get_mag_filter` · По умолчанию `9729`

Фильтр увеличения текстуры, используемый, когда текстура на экране выглядит больше, чем исходное изображение.

<a id="entry-636811fa76079d"></a>

### `min_filter`

Тип `int` · Запись `set_min_filter` · Чтение `get_min_filter` · По умолчанию `9987`

Фильтр уменьшения текстуры, используемый, когда текстура на экране выглядит меньше исходного изображения.

<a id="entry-7bf3761728e0db"></a>

### `wrap_s`

Тип `int` · Запись `set_wrap_s` · Чтение `get_wrap_s` · По умолчанию `10497`

Режим обертывания, используемый для координат текстуры по оси S (горизонтальной).

<a id="entry-55142bf3af3247"></a>

### `wrap_t`

Тип `int` · Запись `set_wrap_t` · Чтение `get_wrap_t` · По умолчанию `10497`

Режим обертывания, используемый для координат текстуры по оси T (вертикальной).

## Дополнительные методы в дампе Windows

<a id="entry-a7735081ae91ff"></a>

### `get_mag_filter() → int`

[gltf_texture_sampler.h, строка 55](../source/modules/f1b9a572b6532a.html#f0)

Возвращает значение свойства `mag_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-564da286a1abd5"></a>

### `set_mag_filter(filter_mode: int) → void`

[gltf_texture_sampler.h, строка 59](../source/modules/f1b9a572b6532a.html#f1)

Записывает значение свойства `mag_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30d67d2de1c4be"></a>

### `get_min_filter() → int`

[gltf_texture_sampler.h, строка 63](../source/modules/f1b9a572b6532a.html#f2)

Возвращает значение свойства `min_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a9b33978cb1a0e"></a>

### `set_min_filter(filter_mode: int) → void`

[gltf_texture_sampler.h, строка 67](../source/modules/f1b9a572b6532a.html#f3)

Записывает значение свойства `min_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-993f14939ffe5e"></a>

### `get_wrap_s() → int`

[gltf_texture_sampler.h, строка 71](../source/modules/f1b9a572b6532a.html#f4)

Возвращает значение свойства `wrap_s`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dfaf97ec217b17"></a>

### `set_wrap_s(wrap_mode: int) → void`

[gltf_texture_sampler.h, строка 75](../source/modules/f1b9a572b6532a.html#f5)

Записывает значение свойства `wrap_s`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-09b363c57e9bd8"></a>

### `get_wrap_t() → int`

[gltf_texture_sampler.h, строка 79](../source/modules/f1b9a572b6532a.html#f6)

Возвращает значение свойства `wrap_t`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6809dd8a4aafee"></a>

### `set_wrap_t(wrap_mode: int) → void`

[gltf_texture_sampler.h, строка 83](../source/modules/f1b9a572b6532a.html#f7)

Записывает значение свойства `wrap_t`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_texture_sampler.cpp](../source/modules/822dbb5db3b381.html)
- [modules/gltf/structures/gltf_texture_sampler.h](../source/modules/f1b9a572b6532a.html)
