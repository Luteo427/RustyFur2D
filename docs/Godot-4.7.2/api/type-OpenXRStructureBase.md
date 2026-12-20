# OpenXRStructureBase

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRStructureBase.xml)

Объект для хранения данных структуры OpenXR.

Объект для хранения структурных данных OpenXR, передаваемых при вызове API OpenXR.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-9100dd86c6bd05"></a>

### `_get_header(next: int) → int`

Модификаторы `virtual`

Точка входа реализации OpenXRStructureBase. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-ae29d88c366593"></a>

### `get_structure_type() → int`

[openxr_structure.cpp, строка 69](../source/modules/384f8e4c2af6c3.html#f4)

Возвращает тип структуры (OpenXR `XrStructureType`), используемый для данной структуры.

## Свойства

<a id="entry-c119d7dc524a06"></a>

### `next`

Тип `OpenXRStructureBase` · Запись `set_next` · Чтение `get_next`

Установка здесь другого структурного объекта связывает эти структуры вместе, расширяя функциональность API. Для получения информации о том, какие структуры можно использовать с конкретным вызовом API, обратитесь к документации OpenXR.

## Дополнительные методы в дампе Windows

<a id="entry-3bb0d7688d6942"></a>

### `set_next(entity: OpenXRStructureBase) → void`

[openxr_structure.cpp, строка 46](../source/modules/384f8e4c2af6c3.html#f1)

Записывает значение свойства `next`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-222b3240b8779b"></a>

### `get_next() → OpenXRStructureBase`

[openxr_structure.cpp, строка 50](../source/modules/384f8e4c2af6c3.html#f2)

Возвращает значение свойства `next`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/openxr_structure.cpp](../source/modules/384f8e4c2af6c3.html)
