# CSGShape3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [GeometryInstance3D](type-GeometryInstance3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/csg/doc_classes/CSGShape3D.xml)

Базовый класс CSG.

Это базовый класс CSG, который обеспечивает поддержку операций CSG для различных узлов CSG в Godot.
**Производительность:** Узлы CSG предназначены только для прототипирования, поскольку они имеют значительные затраты производительности ЦП. Рассмотрите возможность запекания окончательных результатов операций CSG в статическую геометрию, которая заменяет узлы CSG.
Отдельные результаты корневых узлов CSG можно запекать в узлы со статическими ресурсами с помощью меню редактора, которое появляется при выборе корневого узла CSG.
Отдельные корневые узлы CSG также можно запекать в статические ресурсы с помощью скриптов, вызывая `bake_static_mesh` для визуальной сетки или `bake_collision_shape` для физического столкновения.
Все сцены узлов CSG можно запекать в статическую геометрию и экспортировать с помощью редактора экспортера сцен glTF: **Сцена > Экспортировать как... > Сцена glTF 2.0...**

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Prototyping levels with CSG](../manual/tutorials/3d/csg_tools.html)

## Методы

<a id="entry-1793a7657ddbd5"></a>

### `bake_collision_shape() → ConcavePolygonShape3D`

[csg_shape.cpp, строка 939](../source/modules/a81f2e3a53dfac.html#f42)

Возвращает запеченную физику [ConcavePolygonShape3D](type-ConcavePolygonShape3D.md) результата операции CSG этого узла. Возвращает пустую форму, если узел не является корневым узлом CSG или не имеет допустимой геометрии.
**Производительность:** Если операция CSG приводит к очень подробной геометрии со многими гранями, производительность физики будет очень низкой. Вогнутые формы, как правило, следует использовать только для статической геометрии уровня, а не с динамическими объектами, которые движутся.
**Примечание:** Обновления данных сетки CSG откладываются, что означает, что они обновляются с задержкой в один отрисованный кадр. Чтобы избежать получения пустой формы или устаревших данных сетки, обязательно вызовите `await get_tree().process_frame` перед использованием `bake_collision_shape` в `Node._ready` или после изменения свойств в [CSGShape3D](type-CSGShape3D.md).

<a id="entry-475a67ab619979"></a>

### `bake_static_mesh() → ArrayMesh`

[csg_shape.cpp, строка 898](../source/modules/a81f2e3a53dfac.html#f39)

Возвращает запеченный статический [ArrayMesh](type-ArrayMesh.md) результата операции CSG этого узла. Материалы из задействованных узлов CSG добавляются как дополнительные поверхности сетки. Возвращает пустую сетку, если узел не является корневым узлом CSG или не имеет допустимой геометрии.
**Примечание:** Обновления данных сетки CSG откладываются, что означает, что они обновляются с задержкой в один отрисованный кадр. Чтобы избежать получения пустой сетки или устаревших данных сетки, обязательно вызовите `await get_tree().process_frame` перед использованием `bake_static_mesh` в `Node._ready` или после изменения свойств на [CSGShape3D](type-CSGShape3D.md).

<a id="entry-ad2771b99ac719"></a>

### `get_collision_layer_value(layer_number: int) → bool`

[csg_shape.cpp, строка 164](../source/modules/a81f2e3a53dfac.html#f9)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[csg_shape.cpp, строка 182](../source/modules/a81f2e3a53dfac.html#f11)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-fe99905a67b82f"></a>

### `get_meshes() → Array`

[csg_shape.cpp, строка 1140](../source/modules/a81f2e3a53dfac.html#f55)

Модификаторы `const`

Возвращает [Array](type-Array.md) с двумя элементами, первый из которых — [Transform3D](type-Transform3D.md) этого узла, а второй — корень [Mesh](type-Mesh.md) этого узла. Работает только в том случае, если этот узел является корневой формой.
**Примечание:** Обновления данных сетки CSG откладываются, что означает, что они обновляются с задержкой в один отрисованный кадр. Чтобы избежать получения пустой формы или устаревших данных сетки, обязательно вызовите `await get_tree().process_frame` перед использованием `get_meshes` в `Node._ready` или после изменения свойств в [CSGShape3D](type-CSGShape3D.md).

<a id="entry-f7159131dee846"></a>

### `is_root_shape() → bool`

[csg_shape.cpp, строка 230](../source/modules/a81f2e3a53dfac.html#f19)

Модификаторы `const`

Возвращает `true`, если это корневая форма и, следовательно, объект, который визуализируется.

<a id="entry-7649d7348af315"></a>

### `set_collision_layer_value(layer_number: int, value: bool) → void`

[csg_shape.cpp, строка 152](../source/modules/a81f2e3a53dfac.html#f8)

На основе `value` включает или отключает указанный слой в `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[csg_shape.cpp, строка 170](../source/modules/a81f2e3a53dfac.html#f10)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

## Свойства

<a id="entry-34fcdd1f5b2f81"></a>

### `autosmooth`

Тип `bool` · Запись `set_autosmooth` · Чтение `is_autosmooth` · По умолчанию `false`

Включает автоматическое сглаживание. Это отменяет любое сглаживание на узле CSG и вместо этого использует `smoothing_angle` для вычисления нормалей на основе угла между гранями.
Дочерние элементы узла [CSGCombiner3D](type-CSGCombiner3D.md) будут рассматриваться как единая сетка.

<a id="entry-3792cdcdf9cbe9"></a>

### `calculate_tangents`

Тип `bool` · Запись `set_calculate_tangents` · Чтение `is_calculating_tangents` · По умолчанию `true`

Вычислить касательные для формы CSG, что позволяет использовать карты нормалей и высот. Это применяется только к корневой форме, эта настройка игнорируется для любого дочернего элемента. Установка этого параметра на `false` может немного ускорить генерацию формы.

<a id="entry-21af4aaa5736c1"></a>

### `collision_layer`

Тип `int` · Запись `set_collision_layer` · Чтение `get_collision_layer` · По умолчанию `1`

Слои физики, в которых находится эта область.
Объекты, способные сталкиваться, могут существовать в любом из 32 различных слоев. Эти слои работают как система тегов и не являются визуальными. Сталкивающийся объект может использовать эти слои для выбора объектов, с которыми он может столкнуться, используя свойство collision_mask.
Контакт обнаруживается, если объект A находится в любом из слоев, которые сканирует объект B, или объект B находится в любом слое, сканируемом объектом A. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Слои физики этой формы CSG сканируют на предмет столкновений. Действует только если `use_collision` равно `true`. Для получения дополнительной информации см. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации.

<a id="entry-f1b78471c15461"></a>

### `collision_priority`

Тип `float` · Запись `set_collision_priority` · Чтение `get_collision_priority` · По умолчанию `1.0`

Приоритет, используемый для решения столкновения при возникновении проникновения. Действует только если `use_collision` равно `true`. Чем выше приоритет, тем ниже будет проникновение в объект. Это может быть использовано, например, для предотвращения прорыва игрока через границы уровня.

<a id="entry-fde3c952a8ac0a"></a>

### `operation`

Тип `int` · Запись `set_operation` · Чтение `get_operation` · Перечисление `CSGShape3D.Operation` · По умолчанию `0`

Операция, которая выполняется над этой формой. Это игнорируется для первого дочернего узла CSG, поскольку операция выполняется между этим узлом и предыдущим дочерним узлом этого родительского узла.

<a id="entry-58152a2c98fdd9"></a>

### `smoothing_angle`

Тип `float` · Запись `set_smoothing_angle` · Чтение `get_smoothing_angle` · По умолчанию `50.0`

При включении автоматического сглаживания грани с углом между ними, превышающим указанное значение, будут сглаживаться, а грани с меньшим углом останутся острыми.
Примечание: угол меньше 0,1 приведет к отключению всего сглаживания; это можно использовать для повышения производительности.

<a id="entry-74f41318e1a395"></a>

### `snap`

Тип `float` · Запись `set_snap` · Чтение `get_snap`

Это свойство ничего не делает.

**deprecated** Библиотека CSG больше не использует привязку.

<a id="entry-ca21c70a072015"></a>

### `use_collision`

Тип `bool` · Запись `set_use_collision` · Чтение `is_using_collision` · По умолчанию `false`

Добавляет форму столкновения в физический движок для нашей формы CSG. Это всегда будет действовать как статическое тело. Обратите внимание, что форма столкновения все еще активна, даже если сама форма CSG скрыта. См. также `collision_mask` и `collision_priority`.

## Константы и перечисления

<a id="entry-e4e95b63319b3f"></a>

### `OPERATION_UNION`

Значение `0` · Перечисление `Operation`

Геометрия обоих примитивов объединяется, пересекающаяся геометрия удаляется.

<a id="entry-50ec1e433540af"></a>

### `OPERATION_INTERSECTION`

Значение `1` · Перечисление `Operation`

Остается только пересекающаяся геометрия, остальное удаляется.

<a id="entry-43dc28544825ca"></a>

### `OPERATION_SUBTRACTION`

Значение `2` · Перечисление `Operation`

Вторая форма вычитается из первой, оставляя вмятину на ее форме.

## Дополнительные методы в дампе Windows

<a id="entry-90fab5d156255f"></a>

### `set_operation(operation: enum::CSGShape3D.Operation) → void`

[csg_shape.cpp, строка 1095](../source/modules/a81f2e3a53dfac.html#f50)

Записывает значение свойства `operation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d99a058734e47"></a>

### `get_operation() → enum::CSGShape3D.Operation`

[csg_shape.cpp, строка 1101](../source/modules/a81f2e3a53dfac.html#f51)

Возвращает значение свойства `operation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f7a72539448ff9"></a>

### `set_snap(snap: float) → void`

[csg_shape.cpp, строка 235](../source/modules/a81f2e3a53dfac.html#f20)

Записывает значение свойства `snap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d914e0c41fb64a"></a>

### `get_snap() → float`

[csg_shape.cpp, строка 244](../source/modules/a81f2e3a53dfac.html#f21)

Возвращает значение свойства `snap`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ea0c92b816939e"></a>

### `set_use_collision(operation: bool) → void`

[csg_shape.cpp, строка 94](../source/modules/a81f2e3a53dfac.html#f2)

Записывает значение свойства `use_collision`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a128856979b16b"></a>

### `is_using_collision() → bool`

[csg_shape.cpp, строка 126](../source/modules/a81f2e3a53dfac.html#f3)

Возвращает значение свойства `use_collision`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78bc4c93ff9a42"></a>

### `set_collision_layer(layer: int) → void`

[csg_shape.cpp, строка 130](../source/modules/a81f2e3a53dfac.html#f4)

Записывает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62cc84f405b740"></a>

### `get_collision_layer() → int`

[csg_shape.cpp, строка 137](../source/modules/a81f2e3a53dfac.html#f5)

Возвращает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[csg_shape.cpp, строка 141](../source/modules/a81f2e3a53dfac.html#f6)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[csg_shape.cpp, строка 148](../source/modules/a81f2e3a53dfac.html#f7)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0de284fe209dff"></a>

### `set_collision_priority(priority: float) → void`

[csg_shape.cpp, строка 198](../source/modules/a81f2e3a53dfac.html#f13)

Записывает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a001a2604c51e4"></a>

### `get_collision_priority() → float`

[csg_shape.cpp, строка 205](../source/modules/a81f2e3a53dfac.html#f14)

Возвращает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1e7f907f359b55"></a>

### `set_calculate_tangents(enabled: bool) → void`

[csg_shape.cpp, строка 1105](../source/modules/a81f2e3a53dfac.html#f52)

Записывает значение свойства `calculate_tangents`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8eed39aafebb1d"></a>

### `is_calculating_tangents() → bool`

[csg_shape.cpp, строка 1110](../source/modules/a81f2e3a53dfac.html#f53)

Возвращает значение свойства `calculate_tangents`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-978188dd9d237c"></a>

### `set_autosmooth(autosmooth: bool) → void`

[csg_shape.cpp, строка 209](../source/modules/a81f2e3a53dfac.html#f15)

Записывает значение свойства `autosmooth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb941cb0ce3837"></a>

### `is_autosmooth() → bool`

[csg_shape.cpp, строка 215](../source/modules/a81f2e3a53dfac.html#f16)

Возвращает значение свойства `autosmooth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-52455103d305d5"></a>

### `set_smoothing_angle(smoothing_angle: float) → void`

[csg_shape.cpp, строка 219](../source/modules/a81f2e3a53dfac.html#f17)

Записывает значение свойства `smoothing_angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8b03c557909168"></a>

### `get_smoothing_angle() → float`

[csg_shape.cpp, строка 224](../source/modules/a81f2e3a53dfac.html#f18)

Возвращает значение свойства `smoothing_angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/csg/csg_shape.cpp](../source/modules/a81f2e3a53dfac.html)
