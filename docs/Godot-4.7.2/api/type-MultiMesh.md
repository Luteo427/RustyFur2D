# MultiMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MultiMesh.xml)

Обеспечивает высокопроизводительную отрисовку сетки несколько раз с использованием GPU-экземпляров.

MultiMesh обеспечивает низкоуровневое создание экземпляров сетки. Отрисовка тысяч узлов [MeshInstance3D](type-MeshInstance3D.md) может быть медленной, поскольку каждый объект отправляется в графический процессор, а затем отрисовывается индивидуально.
MultiMesh намного быстрее, поскольку он может рисовать тысячи экземпляров за один вызов отрисовки, что приводит к меньшим накладным расходам API.
Недостатком является то, что если экземпляры находятся слишком далеко друг от друга, производительность может снизиться, поскольку каждый экземпляр всегда будет отображаться (они пространственно индексируются как один для всего объекта).
Поскольку экземпляры могут иметь любое поведение, AABB, используемый для видимости, должен быть предоставлен пользователем.
**Примечание:** MultiMesh — это один объект, поэтому применяется то же ограничение на максимальное количество источников света на объект. Это означает, что после того, как максимальное количество источников света будет использовано одним или несколькими экземплярами, остальные экземпляры MultiMesh **не** получат никакого освещения.
**Примечание:** Blend Shapes будут игнорироваться, если используются в MultiMesh.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using MultiMeshInstance](../manual/tutorials/3d/using_multi_mesh_instance.html)
- [Optimization using MultiMeshes](../manual/tutorials/performance/using_multimesh.html)
- [Animating thousands of fish with MultiMeshInstance](../manual/tutorials/performance/vertex_animation/animating_thousands_of_fish.html)

## Методы

<a id="entry-7b2f16832a5684"></a>

### `get_aabb() → AABB`

[multimesh.cpp, строка 330](../source/scene/33a1b7902c8630.html#f31)

Модификаторы `const`

Возвращает ограничивающую рамку, выровненную по оси видимости, в локальном пространстве.

<a id="entry-f8b25e2f513edc"></a>

### `get_instance_color(instance: int) → Color`

[multimesh.cpp, строка 289](../source/scene/33a1b7902c8630.html#f23)

Модификаторы `const`

Получает цветовой множитель конкретного экземпляра.

<a id="entry-37c4ed96a781b5"></a>

### `get_instance_custom_data(instance: int) → Color`

[multimesh.cpp, строка 301](../source/scene/33a1b7902c8630.html#f25)

Модификаторы `const`

Возвращает пользовательские данные, заданные для конкретного экземпляра.

<a id="entry-502d516d22ad59"></a>

### `get_instance_transform(instance: int) → Transform3D`

[multimesh.cpp, строка 271](../source/scene/33a1b7902c8630.html#f20)

Модификаторы `const`

Возвращает [Transform3D](type-Transform3D.md) определенного экземпляра.

<a id="entry-6762a3cd546acc"></a>

### `get_instance_transform_2d(instance: int) → Transform2D`

[multimesh.cpp, строка 277](../source/scene/33a1b7902c8630.html#f21)

Модификаторы `const`

Возвращает [Transform2D](type-Transform2D.md) определенного экземпляра.

<a id="entry-6dab8b1108c788"></a>

### `reset_instance_physics_interpolation(instance: int) → void`

[multimesh.cpp, строка 307](../source/scene/33a1b7902c8630.html#f26)

При использовании *физической интерполяции* эта функция позволяет предотвратить интерполяцию на экземпляре в текущем такте физики. 
Это позволяет мгновенно перемещать экземпляры и обычно должно использоваться при первоначальном размещении экземпляра, такого как пуля, чтобы предотвратить графические сбои.

<a id="entry-430ef01814d9a3"></a>

### `reset_instances_physics_interpolation() → void`

[multimesh.cpp, строка 312](../source/scene/33a1b7902c8630.html#f27)

При использовании *физической интерполяции* эта функция позволяет предотвратить интерполяцию для всех экземпляров в текущем физическом такте.
Это позволяет мгновенно перемещать все экземпляры и обычно должно использоваться при первоначальном размещении экземпляров во избежание графических сбоев.

<a id="entry-86cbd143c7aa0a"></a>

### `set_buffer_interpolated(buffer_curr: PackedFloat32Array, buffer_prev: PackedFloat32Array) → void`

[multimesh.cpp, строка 215](../source/scene/33a1b7902c8630.html#f10)

Альтернатива установке свойства `buffer`, которое можно использовать с *физической интерполяцией*. Этот метод принимает два массива и может устанавливать данные для текущего и предыдущего тика за один раз. Рендерер будет автоматически интерполировать данные в каждом кадре.
Это полезно в ситуациях, когда порядок экземпляров может меняться от тика к тику физики, например, в системах частиц.
Когда порядок экземпляров согласован, более простую альтернативу установки `buffer` все еще можно использовать с интерполяцией.

<a id="entry-c818d35579e8df"></a>

### `set_instance_color(instance: int, color: Color) → void`

[multimesh.cpp, строка 283](../source/scene/33a1b7902c8630.html#f22)

Устанавливает цвет определенного экземпляра путем *умножения* существующих цветов вершин сетки. Это позволяет использовать различную цветовую тонировку для каждого экземпляра.
**Примечание:** Каждый компонент хранится в 32 битах в методах рендеринга Forward+ и Mobile, но упакован в 16 бит в методе рендеринга Compatibility.
Чтобы цвет вступил в силу, убедитесь, что `use_colors` имеет значение `true` на [MultiMesh](type-MultiMesh.md) и `BaseMaterial3D.vertex_color_use_as_albedo` имеет значение `true` на материале. Если вы собираетесь установить абсолютный цвет вместо тонировки, убедитесь, что цвет альбедо материала установлен на чистый белый (`Color(1, 1, 1)`).

<a id="entry-4ee9ed4b130211"></a>

### `set_instance_custom_data(instance: int, custom_data: Color) → void`

[multimesh.cpp, строка 295](../source/scene/33a1b7902c8630.html#f24)

Устанавливает пользовательские данные для определенного экземпляра. `custom_data` — это тип [Color](type-Color.md), содержащий только 4 числа с плавающей точкой.
**Примечание:** Каждое число хранится в 32 битах в методах рендеринга Forward+ и Mobile, но упаковано в 16 бит в методе рендеринга Compatibility.
Для использования пользовательских данных убедитесь, что `use_custom_data` имеет значение `true`.
Эти пользовательские данные экземпляра должны быть доступны вручную в вашем пользовательском шейдере с помощью `INSTANCE_CUSTOM`.

<a id="entry-39791d2dc849f8"></a>

### `set_instance_transform(instance: int, transform: Transform3D) → void`

[multimesh.cpp, строка 258](../source/scene/33a1b7902c8630.html#f18)

Устанавливает [Transform3D](type-Transform3D.md) для определенного экземпляра.

<a id="entry-5894ed065ec61a"></a>

### `set_instance_transform_2d(instance: int, transform: Transform2D) → void`

[multimesh.cpp, строка 264](../source/scene/33a1b7902c8630.html#f19)

Устанавливает [Transform2D](type-Transform2D.md) для определенного экземпляра.

## Свойства

<a id="entry-b8d0c0759bdc1c"></a>

### `buffer`

Тип `PackedFloat32Array` · Запись `set_buffer` · Чтение `get_buffer` · По умолчанию `PackedFloat32Array()`

Упакованные данные экземпляров MultiMesh. Раскладка зависит от формата трансформаций и наличия цвета и пользовательских данных.

<a id="entry-2191923126b0ed"></a>

### `color_array`

Тип `PackedColorArray` · Запись `_set_color_array` · Чтение `_get_color_array`

Массив, содержащий каждый [Color](type-Color.md), используемый всеми экземплярами этой сетки.

**deprecated** Доступ к этому свойству очень медленный. Вместо этого используйте `set_instance_color` и `get_instance_color`.

<a id="entry-56ac30eb97fecc"></a>

### `custom_aabb`

Тип `AABB` · Запись `set_custom_aabb` · Чтение `get_custom_aabb` · По умолчанию `AABB(0, 0, 0, 0, 0, 0)`

Пользовательский AABB для этого ресурса MultiMesh. Установка этого вручную предотвращает дорогостоящие перерасчеты AABB во время выполнения.

<a id="entry-d8e0a88952cd62"></a>

### `custom_data_array`

Тип `PackedColorArray` · Запись `_set_custom_data_array` · Чтение `_get_custom_data_array`

Массив, содержащий каждое пользовательское значение данных, используемое всеми экземплярами этой сетки, как [PackedColorArray](type-PackedColorArray.md).

**deprecated** Доступ к этому свойству очень медленный. Вместо этого используйте `set_instance_custom_data` и `get_instance_custom_data`.

<a id="entry-ee9d31f8ff876f"></a>

### `instance_count`

Тип `int` · Запись `set_instance_count` · Чтение `get_instance_count` · По умолчанию `0`

Количество экземпляров, которые будут отрисованы. Это очищает и (изменяет) размер буферов. Установка формата данных или флагов после этого не даст никакого эффекта.
По умолчанию отрисовываются все экземпляры, но вы можете ограничить это с помощью `visible_instance_count`.

<a id="entry-426ea8fa0121bd"></a>

### `mesh`

Тип `Mesh` · Запись `set_mesh` · Чтение `get_mesh`

[Mesh](type-Mesh.md) ресурс для создания экземпляра.
Внешний вид отдельных экземпляров можно изменить с помощью `set_instance_color` и `set_instance_custom_data`.

<a id="entry-4172ac4c63ac24"></a>

### `physics_interpolation_quality`

Тип `int` · Запись `set_physics_interpolation_quality` · Чтение `get_physics_interpolation_quality` · Перечисление `MultiMesh.PhysicsInterpolationQuality` · По умолчанию `0`

Выберите, следует ли использовать метод интерполяции, который благоприятствует скорости или качеству.
При использовании низких физических тикрейтов (обычно ниже 20) или высоких скоростей вращения объектов вы можете получить лучшие результаты с настройкой высокого качества.
**Примечание:** Высокое качество не равно низкому качеству. За исключением особых случаев, упомянутых выше, качество должно быть сопоставимо с высоким качеством.

<a id="entry-bb38abc3fab621"></a>

### `transform_2d_array`

Тип `PackedVector2Array` · Запись `_set_transform_2d_array` · Чтение `_get_transform_2d_array`

Массив, содержащий каждое значение [Transform2D](type-Transform2D.md), используемое всеми экземплярами этой сетки, как [PackedVector2Array](type-PackedVector2Array.md). Каждое преобразование делится на 3 значения [Vector2](type-Vector2.md), соответствующих `x`, `y` и `origin` преобразований.

**deprecated** Доступ к этому свойству очень медленный. Вместо этого используйте `set_instance_transform_2d` и `get_instance_transform_2d`.

<a id="entry-c9e018a1a6478a"></a>

### `transform_array`

Тип `PackedVector3Array` · Запись `_set_transform_array` · Чтение `_get_transform_array`

Массив, содержащий каждое значение [Transform3D](type-Transform3D.md), используемое всеми экземплярами этой сетки, как [PackedVector3Array](type-PackedVector3Array.md). Каждое преобразование делится на 4 значения [Vector3](type-Vector3.md), соответствующих `x`, `y`, `z` и `origin` преобразований.

**deprecated** Доступ к этому свойству очень медленный. Используйте вместо этого `set_instance_transform` и `get_instance_transform`.

<a id="entry-db157f9ef879f8"></a>

### `transform_format`

Тип `int` · Запись `set_transform_format` · Чтение `get_transform_format` · Перечисление `MultiMesh.TransformFormat` · По умолчанию `0`

Формат преобразования, используемый для преобразования сетки, либо 2D, либо 3D.

<a id="entry-5ed13549195f68"></a>

### `use_colors`

Тип `bool` · Запись `set_use_colors` · Чтение `is_using_colors` · По умолчанию `false`

Если `true`, [MultiMesh](type-MultiMesh.md) будет использовать данные о цвете (см. `set_instance_color`). Может быть установлено только тогда, когда `instance_count` равно `0` или меньше. Это означает, что вам нужно вызвать этот метод перед установкой количества экземпляров или временно сбросить его до `0`.

<a id="entry-82ff2c4f1d30dd"></a>

### `use_custom_data`

Тип `bool` · Запись `set_use_custom_data` · Чтение `is_using_custom_data` · По умолчанию `false`

Если `true`, [MultiMesh](type-MultiMesh.md) будет использовать пользовательские данные (см. `set_instance_custom_data`). Может быть установлено только тогда, когда `instance_count` равно `0` или меньше. Это означает, что вам нужно вызвать этот метод перед установкой количества экземпляров или временно сбросить его до `0`.

<a id="entry-ccb1a0664d0ab1"></a>

### `visible_instance_count`

Тип `int` · Запись `set_visible_instance_count` · Чтение `get_visible_instance_count` · По умолчанию `-1`

Ограничивает количество отрисовываемых экземпляров, -1 отрисовывает все экземпляры. Изменение этого значения не изменяет размеры буферов.

## Константы и перечисления

<a id="entry-c9b7bc205a00ce"></a>

### `TRANSFORM_2D`

Значение `0` · Перечисление `TransformFormat`

Используйте это при использовании 2D-преобразований.

<a id="entry-100dcdc68ed49b"></a>

### `TRANSFORM_3D`

Значение `1` · Перечисление `TransformFormat`

Используйте это при использовании 3D-преобразований.

<a id="entry-682ab7931fb72d"></a>

### `INTERP_QUALITY_FAST`

Значение `0` · Перечисление `PhysicsInterpolationQuality`

Всегда выполняйте интерполяцию с использованием Basis lerping, что в некоторых ситуациях может приводить к появлению артефактов деформации.

<a id="entry-1c5619a83a7e4b"></a>

### `INTERP_QUALITY_HIGH`

Значение `1` · Перечисление `PhysicsInterpolationQuality`

По возможности пытайтесь выполнить интерполяцию с использованием Basis slerping (сферической линейной интерполяции), в противном случае прибегните к lerping.

## Дополнительные методы в дампе Windows

<a id="entry-49f615b6512693"></a>

### `set_mesh(mesh: Mesh) → void`

[multimesh.cpp, строка 219](../source/scene/33a1b7902c8630.html#f11)

Записывает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f0865df0416333"></a>

### `get_mesh() → Mesh`

[multimesh.cpp, строка 228](../source/scene/33a1b7902c8630.html#f12)

Возвращает значение свойства `mesh`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-911a17c0ea37cd"></a>

### `set_use_colors(enable: bool) → void`

[multimesh.cpp, строка 338](../source/scene/33a1b7902c8630.html#f33)

Записывает значение свойства `use_colors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9906f5c2c937b3"></a>

### `is_using_colors() → bool`

[multimesh.cpp, строка 343](../source/scene/33a1b7902c8630.html#f34)

Возвращает значение свойства `use_colors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cf814f17b2e4c6"></a>

### `set_use_custom_data(enable: bool) → void`

[multimesh.cpp, строка 347](../source/scene/33a1b7902c8630.html#f35)

Записывает значение свойства `use_custom_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7b5e46e3365c5"></a>

### `is_using_custom_data() → bool`

[multimesh.cpp, строка 352](../source/scene/33a1b7902c8630.html#f36)

Возвращает значение свойства `use_custom_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-33d779b4b2b00d"></a>

### `set_transform_format(format: enum::MultiMesh.TransformFormat) → void`

[multimesh.cpp, строка 356](../source/scene/33a1b7902c8630.html#f37)

Записывает значение свойства `transform_format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-686aa256362a59"></a>

### `get_transform_format() → enum::MultiMesh.TransformFormat`

[multimesh.cpp, строка 361](../source/scene/33a1b7902c8630.html#f38)

Возвращает значение свойства `transform_format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e4f336459b5a2"></a>

### `set_instance_count(count: int) → void`

[multimesh.cpp, строка 232](../source/scene/33a1b7902c8630.html#f13)

Записывает значение свойства `instance_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1ed1b32af7572c"></a>

### `get_instance_count() → int`

[multimesh.cpp, строка 238](../source/scene/33a1b7902c8630.html#f14)

Возвращает значение свойства `instance_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cdd0e9df3c38f8"></a>

### `set_visible_instance_count(count: int) → void`

[multimesh.cpp, строка 242](../source/scene/33a1b7902c8630.html#f15)

Записывает значение свойства `visible_instance_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-11c04b20aa9926"></a>

### `get_visible_instance_count() → int`

[multimesh.cpp, строка 249](../source/scene/33a1b7902c8630.html#f16)

Возвращает значение свойства `visible_instance_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6603c2b44c0c1b"></a>

### `set_physics_interpolation_quality(quality: enum::MultiMesh.PhysicsInterpolationQuality) → void`

[multimesh.cpp, строка 253](../source/scene/33a1b7902c8630.html#f17)

Записывает значение свойства `physics_interpolation_quality`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0491d8ba945102"></a>

### `get_physics_interpolation_quality() → enum::MultiMesh.PhysicsInterpolationQuality`

[multimesh.h, строка 104](../source/scene/87a2891e3b4a03.html#f0)

Возвращает значение свойства `physics_interpolation_quality`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef423189f62256"></a>

### `set_custom_aabb(aabb: AABB) → void`

[multimesh.cpp, строка 320](../source/scene/33a1b7902c8630.html#f29)

Записывает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2e88bed7026882"></a>

### `get_custom_aabb() → AABB`

[multimesh.cpp, строка 326](../source/scene/33a1b7902c8630.html#f30)

Возвращает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ebe1b692572c1d"></a>

### `get_buffer() → PackedFloat32Array`

[multimesh.cpp, строка 211](../source/scene/33a1b7902c8630.html#f9)

Возвращает значение свойства `buffer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f9d0421b3a4605"></a>

### `set_buffer(buffer: PackedFloat32Array) → void`

[multimesh.cpp, строка 198](../source/scene/33a1b7902c8630.html#f8)

Записывает значение свойства `buffer`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/multimesh.cpp](../source/scene/33a1b7902c8630.html)
- [scene/resources/multimesh.h](../source/scene/87a2891e3b4a03.html)
