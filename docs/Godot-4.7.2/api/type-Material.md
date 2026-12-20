# Material

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Material.xml)

Виртуальный базовый класс для применения визуальных свойств к объекту, таких как цвет и шероховатость.

[Material](type-Material.md) — это базовый ресурс, используемый для раскрашивания и затенения геометрии. Все материалы наследуются от него, и почти все производные узлы [VisualInstance3D](type-VisualInstance3D.md) содержат [Material](type-Material.md). Несколько флагов и параметров являются общими для всех типов материалов и настраиваются здесь.
Важно, что вы можете наследовать от [Material](type-Material.md), чтобы создать свой собственный тип материала в скрипте или в GDExtension.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Material Testers Demo](https://godotengine.org/asset-library/asset/2742)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-02d80a46f38f22"></a>

### `_can_do_next_pass() → bool`

[material.cpp, строка 142](../source/scene/28012627e073e8.html#f11)

Модификаторы `virtual const`

Выводится только с целью переопределения. Эту функцию нельзя вызвать напрямую. Используется внутренне для определения, следует ли показывать `next_pass` в редакторе или нет.

<a id="entry-00063fb4b2c6e0"></a>

### `_can_use_render_priority() → bool`

[material.cpp, строка 148](../source/scene/28012627e073e8.html#f12)

Модификаторы `virtual const`

Выводится только с целью переопределения. Эту функцию нельзя вызвать напрямую. Используется внутренне для определения того, следует ли показывать `render_priority` в редакторе или нет.

<a id="entry-1ef16609cd6f38"></a>

### `_get_shader_mode() → int`

Модификаторы `virtual required const`

Перечисление результата `Shader.Mode`

Только для целей переопределения. Эту функцию нельзя вызвать напрямую. Используется внутри различными инструментами редактора.

<a id="entry-2ddb3ac80b3aeb"></a>

### `_get_shader_rid() → RID`

Модификаторы `virtual required const`

Открывается только для переопределения. Эту функцию нельзя вызвать напрямую. Используется внутри различными инструментами редактора. Используется для доступа к RID [Shader](type-Shader.md) [Material](type-Material.md).

<a id="entry-a79ce462386256"></a>

### `create_placeholder() → Resource`

[material.cpp, строка 154](../source/scene/28012627e073e8.html#f13)

Модификаторы `const`

Создает версию-заполнитель этого ресурса ([PlaceholderMaterial](type-PlaceholderMaterial.md)).

<a id="entry-1a5f51f0416056"></a>

### `inspect_native_shader_code() → void`

[material.cpp, строка 123](../source/scene/28012627e073e8.html#f8)

Доступно только при запуске в редакторе. Открывает всплывающее окно, визуализирующее сгенерированный код шейдера, включая все варианты и внутренний код шейдера. См. также `Shader.inspect_native_shader_code`.

## Свойства

<a id="entry-ff3e37d10d8977"></a>

### `next_pass`

Тип `Material` · Запись `set_next_pass` · Чтение `get_next_pass`

Устанавливает [Material](type-Material.md), который будет использоваться для следующего прохода. Это снова визуализирует объект с использованием другого материала.
**Примечание:** Материалы `next_pass` не обязательно отрисовываются сразу после исходного [Material](type-Material.md). Порядок отрисовки определяется свойствами материала, `render_priority` и расстоянием до камеры.
**Примечание:** Это применимо только к [StandardMaterial3D](type-StandardMaterial3D.md) и [ShaderMaterial](type-ShaderMaterial.md) с типом «Spatial».

<a id="entry-fa47ca23636eb6"></a>

### `render_priority`

Тип `int` · Запись `set_render_priority` · Чтение `get_render_priority`

Устанавливает приоритет рендеринга для объектов в 3D-сценах. Объекты с более высоким приоритетом будут отсортированы перед объектами с более низким приоритетом. Другими словами, все объекты с `render_priority` `1` будут отрисовываться поверх всех объектов с `render_priority` `0`.
**Примечание:** Это применимо только к [StandardMaterial3D](type-StandardMaterial3D.md) и [ShaderMaterial](type-ShaderMaterial.md) с типом "Spatial".
**Примечание:** Это не повлияет на то, как прозрачные объекты сортируются относительно непрозрачных объектов или как динамические сетки будут сортироваться относительно других непрозрачных сеток. Это связано с тем, что все прозрачные объекты отрисовываются после всех непрозрачных объектов, а все динамические непрозрачные сетки отрисовываются до других непрозрачных сеток.

## Константы и перечисления

<a id="entry-42cafcec89e6e7"></a>

### `RENDER_PRIORITY_MAX`

Значение `127`

Максимальное значение параметра `render_priority`.

<a id="entry-7dd9761be0ffb0"></a>

### `RENDER_PRIORITY_MIN`

Значение `-128`

Минимальное значение параметра `render_priority`.

## Дополнительные методы в дампе Windows

<a id="entry-7ed7acce04f84e"></a>

### `set_next_pass(next_pass: Material) → void`

[material.cpp, строка 45](../source/scene/28012627e073e8.html#f0)

Записывает значение свойства `next_pass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d5f2431db32023"></a>

### `get_next_pass() → Material`

[material.cpp, строка 66](../source/scene/28012627e073e8.html#f1)

Возвращает значение свойства `next_pass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06be24a5d7516b"></a>

### `set_render_priority(priority: int) → void`

[material.cpp, строка 70](../source/scene/28012627e073e8.html#f2)

Записывает значение свойства `render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-700631d002b264"></a>

### `get_render_priority() → int`

[material.cpp, строка 81](../source/scene/28012627e073e8.html#f3)

Возвращает значение свойства `render_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/material.cpp](../source/scene/28012627e073e8.html)
- [scene/resources/material.h](../source/scene/b3450a0db2b898.html)
