# VisualShaderNodeParticleMultiplyByAxisAngle

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleMultiplyByAxisAngle.xml)

Вспомогательный узел визуального шейдера для умножения положения и вращения частиц.

Этот узел помогает умножить вектор входного положения на вращение с использованием определенной оси. Предназначен для работы с излучателями.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-6debdce8768830"></a>

### `degrees_mode`

Тип `bool` · Запись `set_degrees_mode` · Чтение `is_degrees_mode` · По умолчанию `true`

Если `true`, угол будет интерпретироваться в градусах, а не в радианах.

## Дополнительные методы в дампе Windows

<a id="entry-39b98540b84b63"></a>

### `set_degrees_mode(enabled: bool) → void`

[visual_shader_particle_nodes.cpp, строка 808](../source/modules/7a20c6972d9c7a.html#f68)

Записывает значение свойства `degrees_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dbcd894284d789"></a>

### `is_degrees_mode() → bool`

[visual_shader_particle_nodes.cpp, строка 813](../source/modules/7a20c6972d9c7a.html#f69)

Возвращает значение свойства `degrees_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.h](../source/modules/94e3353e40c7ab.html)
