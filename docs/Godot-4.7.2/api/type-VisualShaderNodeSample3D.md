# VisualShaderNodeSample3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeSample3D.xml)

Базовый узел для узлов, которые выбирают 3D-текстуры в графе визуального шейдера.

Виртуальный класс, вместо него используйте потомков.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-0c60bc7c7da078"></a>

### `source`

Тип `int` · Запись `set_source` · Чтение `get_source` · Перечисление `VisualShaderNodeSample3D.Source` · По умолчанию `0`

Тип источника входных данных.

## Константы и перечисления

<a id="entry-4f397dc1f0a0b1"></a>

### `SOURCE_TEXTURE`

Значение `0` · Перечисление `Source`

Создает внутреннюю униформу и предоставляет способ ее назначения внутри узла.

<a id="entry-b70db020dadc58"></a>

### `SOURCE_PORT`

Значение `1` · Перечисление `Source`

Используйте однородную текстуру из порта сэмплера.

<a id="entry-f941cd5e9786ce"></a>

### `SOURCE_MAX`

Значение `2` · Перечисление `Source`

Представляет размер перечисления `Source`.

## Дополнительные методы в дампе Windows

<a id="entry-4bf7651242358d"></a>

### `set_source(value: enum::VisualShaderNodeSample3D.Source) → void`

[visual_shader_nodes.cpp, строка 1307](../source/modules/da1c5bf4357422.html#f188)

Записывает значение свойства `source`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e01183d961daee"></a>

### `get_source() → enum::VisualShaderNodeSample3D.Source`

[visual_shader_nodes.cpp, строка 1316](../source/modules/da1c5bf4357422.html#f189)

Возвращает значение свойства `source`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_nodes.cpp](../source/modules/da1c5bf4357422.html)
- [modules/visual_shader/vs_nodes/visual_shader_nodes.h](../source/modules/1efb68b592e96c.html)
