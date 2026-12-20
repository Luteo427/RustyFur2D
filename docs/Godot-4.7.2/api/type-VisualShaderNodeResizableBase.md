# VisualShaderNodeResizableBase

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeResizableBase.xml)

Базовый класс для изменяемых по размеру узлов в графе визуального шейдера.

Узлы с изменяемыми размерами имеют ручку, которая позволяет пользователю изменять их размер по мере необходимости.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2(0, 0)`

Размер узла в графе визуального шейдера.

## Дополнительные методы в дампе Windows

<a id="entry-cd9b5d090621dc"></a>

### `set_size(size: Vector2) → void`

[visual_shader.cpp, строка 4611](../source/modules/e5cf25a250a153.html#f208)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6aa39f0f65aba"></a>

### `get_size() → Vector2`

[visual_shader.cpp, строка 4615](../source/modules/e5cf25a250a153.html#f209)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/visual_shader.cpp](../source/modules/e5cf25a250a153.html)
