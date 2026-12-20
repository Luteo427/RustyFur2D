# VisualShaderNodeParticleAccelerator

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleAccelerator.xml)

Узел визуального шейдера, ускоряющий частицы.

Ускоритель частиц можно использовать на этапе "process" шейдера частиц. Он ускорит частицы. Подключите его к выходному порту Velocity.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-4f301d4582646f"></a>

### `mode`

Тип `int` · Запись `set_mode` · Чтение `get_mode` · Перечисление `VisualShaderNodeParticleAccelerator.Mode` · По умолчанию `0`

Определяет, каким образом будут ускоряться частицы.

## Константы и перечисления

<a id="entry-ed1205b2f1be84"></a>

### `MODE_LINEAR`

Значение `0` · Перечисление `Mode`

Частицы будут ускоряться в зависимости от их скорости.

<a id="entry-f204261e95a52a"></a>

### `MODE_RADIAL`

Значение `1` · Перечисление `Mode`

Частицы будут ускоряться по направлению к центру или от него.

<a id="entry-2b7d6ed952e2b1"></a>

### `MODE_TANGENTIAL`

Значение `2` · Перечисление `Mode`

Частицы будут ускоряться по касательной к радиус-вектору от центра к своему местоположению.

<a id="entry-153bf80cf993e6"></a>

### `MODE_MAX`

Значение `3` · Перечисление `Mode`

Представляет размер перечисления `Mode`.

## Дополнительные методы в дампе Windows

<a id="entry-cfeb8c103e48ed"></a>

### `set_mode(mode: enum::VisualShaderNodeParticleAccelerator.Mode) → void`

[visual_shader_particle_nodes.cpp, строка 1143](../source/modules/7a20c6972d9c7a.html#f109)

Записывает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-540bb641f0ae74"></a>

### `get_mode() → enum::VisualShaderNodeParticleAccelerator.Mode`

[visual_shader_particle_nodes.cpp, строка 1152](../source/modules/7a20c6972d9c7a.html#f110)

Возвращает значение свойства `mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.h](../source/modules/94e3353e40c7ab.html)
