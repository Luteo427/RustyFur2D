# GLTFTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFTexture.xml)

GLTFTexture представляет текстуру в файле glTF.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Свойства

<a id="entry-3911df6d628f84"></a>

### `sampler`

Тип `int` · Запись `set_sampler` · Чтение `get_sampler` · По умолчанию `-1`

ID сэмплера текстуры, который будет использоваться при сэмплировании изображения. Если -1, то используется сэмплер текстуры по умолчанию (линейная фильтрация и повторное обертывание по обеим осям).

<a id="entry-c3b0edbf3252eb"></a>

### `src_image`

Тип `int` · Запись `set_src_image` · Чтение `get_src_image` · По умолчанию `-1`

Индекс изображения, связанного с этой текстурой, см. `GLTFState.get_images`. Если -1, то этой текстуре не назначено изображение.

## Дополнительные методы в дампе Windows

<a id="entry-14e3778efb26f3"></a>

### `get_src_image() → int`

[gltf_texture.cpp, строка 45](../source/modules/c37a82f70eae6c.html#f1)

Возвращает значение свойства `src_image`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c23907a6c2602c"></a>

### `set_src_image(src_image: int) → void`

[gltf_texture.cpp, строка 49](../source/modules/c37a82f70eae6c.html#f2)

Записывает значение свойства `src_image`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7864f47c2d7bbd"></a>

### `get_sampler() → int`

[gltf_texture.cpp, строка 53](../source/modules/c37a82f70eae6c.html#f3)

Возвращает значение свойства `sampler`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-961da6566071d0"></a>

### `set_sampler(sampler: int) → void`

[gltf_texture.cpp, строка 57](../source/modules/c37a82f70eae6c.html#f4)

Записывает значение свойства `sampler`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_texture.cpp](../source/modules/c37a82f70eae6c.html)
