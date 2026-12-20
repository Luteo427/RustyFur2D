# GLTFSpecGloss

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFSpecGloss.xml)

Архивное расширение glTF для зеркальных/глянцевых материалов.

KHR_materials_pbrSpecularGlossiness — это архивное расширение glTF. Это означает, что оно устарело и не рекомендуется для новых файлов. Однако оно по-прежнему поддерживается для загрузки старых файлов.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [KHR_materials_pbrSpecularGlossiness glTF extension spec](https://github.com/KhronosGroup/glTF/blob/main/extensions/2.0/Archived/KHR_materials_pbrSpecularGlossiness)

## Свойства

<a id="entry-90b4f0c4fd7f60"></a>

### `diffuse_factor`

Тип `Color` · Запись `set_diffuse_factor` · Чтение `get_diffuse_factor` · По умолчанию `Color(1, 1, 1, 1)`

Коэффициент отражения диффузии материала.

<a id="entry-70aa6d88834f47"></a>

### `diffuse_img`

Тип `Image` · Запись `set_diffuse_img` · Чтение `get_diffuse_img`

Диффузная текстура.

<a id="entry-6a61a825990457"></a>

### `gloss_factor`

Тип `float` · Запись `set_gloss_factor` · Чтение `get_gloss_factor` · По умолчанию `1.0`

Глянцевитость или гладкость материала.

<a id="entry-d9109d73e9ea6c"></a>

### `spec_gloss_img`

Тип `Image` · Запись `set_spec_gloss_img` · Чтение `get_spec_gloss_img`

Текстура зеркального блеска.

<a id="entry-7ffe17792d994e"></a>

### `specular_factor`

Тип `Color` · Запись `set_specular_factor` · Чтение `get_specular_factor` · По умолчанию `Color(1, 1, 1, 1)`

Зеркальный цвет RGB материала. Альфа-канал не используется.

## Дополнительные методы в дампе Windows

<a id="entry-ed7a945db902b6"></a>

### `get_diffuse_img() → Image`

[gltf_spec_gloss.cpp, строка 55](../source/modules/e411dd3c57c864.html#f1)

Возвращает значение свойства `diffuse_img`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5492c890b9ea9b"></a>

### `set_diffuse_img(diffuse_img: Image) → void`

[gltf_spec_gloss.cpp, строка 59](../source/modules/e411dd3c57c864.html#f2)

Записывает значение свойства `diffuse_img`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c5db905356914a"></a>

### `get_diffuse_factor() → Color`

[gltf_spec_gloss.cpp, строка 63](../source/modules/e411dd3c57c864.html#f3)

Возвращает значение свойства `diffuse_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78dd6dc707fcdc"></a>

### `set_diffuse_factor(diffuse_factor: Color) → void`

[gltf_spec_gloss.cpp, строка 67](../source/modules/e411dd3c57c864.html#f4)

Записывает значение свойства `diffuse_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47c111d789020a"></a>

### `get_gloss_factor() → float`

[gltf_spec_gloss.cpp, строка 71](../source/modules/e411dd3c57c864.html#f5)

Возвращает значение свойства `gloss_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c6f9d955841a53"></a>

### `set_gloss_factor(gloss_factor: float) → void`

[gltf_spec_gloss.cpp, строка 75](../source/modules/e411dd3c57c864.html#f6)

Записывает значение свойства `gloss_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c85bde2f4a122"></a>

### `get_specular_factor() → Color`

[gltf_spec_gloss.cpp, строка 79](../source/modules/e411dd3c57c864.html#f7)

Возвращает значение свойства `specular_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4baf8856a14acf"></a>

### `set_specular_factor(specular_factor: Color) → void`

[gltf_spec_gloss.cpp, строка 83](../source/modules/e411dd3c57c864.html#f8)

Записывает значение свойства `specular_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94bc497f321ae4"></a>

### `get_spec_gloss_img() → Image`

[gltf_spec_gloss.cpp, строка 87](../source/modules/e411dd3c57c864.html#f9)

Возвращает значение свойства `spec_gloss_img`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ab23aaaebba67"></a>

### `set_spec_gloss_img(spec_gloss_img: Image) → void`

[gltf_spec_gloss.cpp, строка 91](../source/modules/e411dd3c57c864.html#f10)

Записывает значение свойства `spec_gloss_img`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/extensions/gltf_spec_gloss.cpp](../source/modules/e411dd3c57c864.html)
