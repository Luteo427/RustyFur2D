# GLTFAnimation

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFAnimation.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)

## Методы

<a id="entry-42a7e1515caa1e"></a>

### `get_additional_data(extension_name: StringName) → Variant`

[gltf_animation.cpp, строка 106](../source/modules/7e9cac4fbfba75.html#f11)

Получает дополнительные произвольные данные в этом экземпляре [GLTFAnimation](type-GLTFAnimation.md). Это можно использовать для хранения данных о состоянии каждого узла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а возвращаемое значение может быть любым, которое вы зададите. Если ничего не задано, возвращаемое значение равно `null`.

<a id="entry-200d0d9f98acfa"></a>

### `set_additional_data(extension_name: StringName, additional_data: Variant) → void`

[gltf_animation.cpp, строка 110](../source/modules/7e9cac4fbfba75.html#f12)

Устанавливает дополнительные произвольные данные в этом экземпляре [GLTFAnimation](type-GLTFAnimation.md). Это можно использовать для хранения данных о состоянии каждого узла в классах [GLTFDocumentExtension](type-GLTFDocumentExtension.md), что важно, поскольку они не имеют состояния.
Первым аргументом должно быть имя [GLTFDocumentExtension](type-GLTFDocumentExtension.md) (не обязательно совпадать с именем расширения в файле glTF), а вторым аргументом может быть все, что угодно.

## Свойства

<a id="entry-ace6e5dff057be"></a>

### `loop`

Тип `bool` · Запись `set_loop` · Чтение `get_loop` · По умолчанию `false`

Признак циклического воспроизведения анимации glTF при преобразовании в Animation.

<a id="entry-bdaa4a3f3b4530"></a>

### `original_name`

Тип `String` · Запись `set_original_name` · Чтение `get_original_name` · По умолчанию `""`

Оригинальное название анимации.

## Дополнительные методы в дампе Windows

<a id="entry-a5b96c0d0033ae"></a>

### `get_original_name() → String`

[gltf_animation.cpp, строка 75](../source/modules/7e9cac4fbfba75.html#f3)

Возвращает значение свойства `original_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a63b925d0610bd"></a>

### `set_original_name(original_name: String) → void`

[gltf_animation.cpp, строка 79](../source/modules/7e9cac4fbfba75.html#f4)

Записывает значение свойства `original_name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-28e0939c97a709"></a>

### `get_loop() → bool`

[gltf_animation.cpp, строка 83](../source/modules/7e9cac4fbfba75.html#f5)

Возвращает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf3621be6ea138"></a>

### `set_loop(loop: bool) → void`

[gltf_animation.cpp, строка 87](../source/modules/7e9cac4fbfba75.html#f6)

Записывает значение свойства `loop`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/structures/gltf_animation.cpp](../source/modules/7e9cac4fbfba75.html)
