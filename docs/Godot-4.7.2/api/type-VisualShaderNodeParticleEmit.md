# VisualShaderNodeParticleEmit

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualShaderNode](type-VisualShaderNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/visual_shader/doc_classes/VisualShaderNodeParticleEmit.xml)

Узел визуального шейдера, который заставляет испускать частицу из суб-эмиттера.

Этот узел внутренне вызывает метод шейдера `emit_subparticle`. Он испустит частицу из настроенного суб-передатчика и также позволяет настроить способ ее испускания. Требуется суб-передатчика, назначенный узлу частиц с этим шейдером.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-f826edb6c33e8e"></a>

### `flags`

Тип `int` · Запись `set_flags` · Чтение `get_flags` · Перечисление `VisualShaderNodeParticleEmit.EmitFlags` · По умолчанию `31`

Флаги, используемые для переопределения свойств, определенных в технологическом материале суб-передатчика.

## Константы и перечисления

<a id="entry-ff1c9a17a3c975"></a>

### `EMIT_FLAG_POSITION`

Значение `1` · Перечисление `EmitFlags`

Если эта опция включена, частица начинает движение с позиции, определяемой этим узлом.

<a id="entry-6de3b7105dedc2"></a>

### `EMIT_FLAG_ROT_SCALE`

Значение `2` · Перечисление `EmitFlags`

Если эта опция включена, частица запускается с вращением и масштабом, определенными этим узлом.

<a id="entry-c0970d12033af8"></a>

### `EMIT_FLAG_VELOCITY`

Значение `4` · Перечисление `EmitFlags`

Если эта опция включена, частица начинает движение со скоростью, определяемой этим узлом.

<a id="entry-08bc867cc87631"></a>

### `EMIT_FLAG_COLOR`

Значение `8` · Перечисление `EmitFlags`

Если эта опция включена, частица запускается с цветом, определенным этим узлом.

<a id="entry-21d17473c3c550"></a>

### `EMIT_FLAG_CUSTOM`

Значение `16` · Перечисление `EmitFlags`

Если включено, частица запускается с данными `CUSTOM`, определенными этим узлом.

## Дополнительные методы в дампе Windows

<a id="entry-730f94b95c01af"></a>

### `set_flags(flags: enum::VisualShaderNodeParticleEmit.EmitFlags) → void`

[visual_shader_particle_nodes.cpp, строка 1529](../source/modules/7a20c6972d9c7a.html#f131)

Записывает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd6b47097b348e"></a>

### `get_flags() → enum::VisualShaderNodeParticleEmit.EmitFlags`

[visual_shader_particle_nodes.cpp, строка 1534](../source/modules/7a20c6972d9c7a.html#f132)

Возвращает значение свойства `flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.cpp](../source/modules/7a20c6972d9c7a.html)
- [modules/visual_shader/vs_nodes/visual_shader_particle_nodes.h](../source/modules/94e3353e40c7ab.html)
