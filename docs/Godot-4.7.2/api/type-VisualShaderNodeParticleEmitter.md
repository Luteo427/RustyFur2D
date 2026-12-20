# VisualShaderNodeParticleEmitter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleEmitter.xml)

Базовый класс для излучателей частиц.

Узлы-излучатели частиц могут использоваться на этапе "старта" шейдеров частиц, и они определяют начальную позицию частиц. Подключите их к выходному порту Position.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Свойства

<a id="entry-be07e5fe065e87"></a>

### `mode_2d`

Тип `bool` · Запись `set_mode_2d` · Чтение `is_mode_2d` · По умолчанию `false`

Если `true`, результат этого эмиттера проецируется в 2D-пространство. По умолчанию это `false` и предназначено для использования в 3D-пространстве.

## Дополнительные методы в дампе Windows

<a id="entry-16ba78e163fd45"></a>

### `set_mode_2d(enabled: bool) → void`

[visual_shader_particle_nodes.cpp, строка 62](../source/modules/7a20c6972d9c7a.html#f4)

Записывает значение свойства `mode_2d`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5d2a632dc08a4f"></a>

### `is_mode_2d() → bool`

[visual_shader_particle_nodes.cpp, строка 70](../source/modules/7a20c6972d9c7a.html#f5)

Возвращает значение свойства `mode_2d`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.h](../source/modules/94e3353e40c7ab.html)
