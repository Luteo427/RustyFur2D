# CollisionObject2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CollisionObject2D.xml)

Абстрактный базовый класс для 2D физических объектов.

Абстрактный базовый класс для 2D-объектов физики. [CollisionObject2D](type-CollisionObject2D.md) может содержать любое количество [Shape2D](type-Shape2D.md) для столкновения. Каждая форма должна быть назначена *владельцу формы*. Владельцы формы не являются узлами и не отображаются в редакторе, но доступны через код с использованием методов `shape_owner_*`.
**Примечание:** Поддерживаются только столкновения между объектами в пределах одного холста (холст [Viewport](type-Viewport.md) или [CanvasLayer](type-CanvasLayer.md)). Поведение столкновений между объектами в разных холстах не определено.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-d2a2afa68a5af1"></a>

### `_input_event(viewport: Viewport, event: InputEvent, shape_idx: int) → void`

Модификаторы `virtual`

Принимает необработанные [InputEvent](type-InputEvent.md). `shape_idx` — это дочерний индекс нажатого [Shape2D](type-Shape2D.md). Подключитесь к `input_event`, чтобы легко получать эти события.
**Примечание:** `_input_event` требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`.

<a id="entry-a1b95988b85d29"></a>

### `_mouse_enter() → void`

[collision_object_2d.cpp, строка 545](../source/scene/87820bbdf1f3f3.html#f40)

Модификаторы `virtual`

Вызывается, когда указатель мыши входит в любую из фигур этого объекта. Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Обратите внимание, что перемещение между различными фигурами в пределах одного [CollisionObject2D](type-CollisionObject2D.md) не приведет к вызову этой функции.

<a id="entry-62c9a9988e6fec"></a>

### `_mouse_exit() → void`

[collision_object_2d.cpp, строка 550](../source/scene/87820bbdf1f3f3.html#f41)

Модификаторы `virtual`

Вызывается, когда указатель мыши покидает все формы этого объекта. Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Обратите внимание, что перемещение между различными формами в пределах одного [CollisionObject2D](type-CollisionObject2D.md) не приведет к вызову этой функции.

<a id="entry-f4af34f4b6ffe0"></a>

### `_mouse_shape_enter(shape_idx: int) → void`

[collision_object_2d.cpp, строка 555](../source/scene/87820bbdf1f3f3.html#f42)

Модификаторы `virtual`

Вызывается, когда указатель мыши входит в любую из фигур этого объекта или перемещается из одной фигуры в другую. `shape_idx` — это дочерний индекс вновь введенного [Shape2D](type-Shape2D.md). Требует, чтобы `input_pickable` был `true` и был вызван хотя бы один бит `collision_layer`.

<a id="entry-052dc51a18c4f0"></a>

### `_mouse_shape_exit(shape_idx: int) → void`

[collision_object_2d.cpp, строка 560](../source/scene/87820bbdf1f3f3.html#f43)

Модификаторы `virtual`

Вызывается, когда указатель мыши покидает любую из фигур этого объекта. `shape_idx` — это дочерний индекс выведенного [Shape2D](type-Shape2D.md). Требует, чтобы `input_pickable` был `true` и был вызван хотя бы один бит `collision_layer`.

<a id="entry-62c92cc2d8b8c6"></a>

### `create_shape_owner(owner: Object) → int`

[collision_object_2d.cpp, строка 295](../source/scene/87820bbdf1f3f3.html#f15)

Создает нового владельца формы для данного объекта. Возвращает `owner_id` нового владельца для дальнейшего использования.

<a id="entry-ad2771b99ac719"></a>

### `get_collision_layer_value(layer_number: int) → bool`

[collision_object_2d.cpp, строка 181](../source/scene/87820bbdf1f3f3.html#f6)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[collision_object_2d.cpp, строка 199](../source/scene/87820bbdf1f3f3.html#f8)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[collision_object_2d.h, строка 177](../source/scene/915493f30989d0.html#f2)

Модификаторы `const`

Возвращает [RID](type-RID.md) объекта.

<a id="entry-56accc59813d8d"></a>

### `get_shape_owner_one_way_collision_direction(owner_id: int) → Vector2`

[collision_object_2d.cpp, строка 394](../source/scene/87820bbdf1f3f3.html#f24)

Модификаторы `const`

Возвращает `one_way_collision_direction` владельца фигуры, идентифицированного заданным `owner_id`.

<a id="entry-4b3cebdc3447e0"></a>

### `get_shape_owner_one_way_collision_margin(owner_id: int) → float`

[collision_object_2d.cpp, строка 388](../source/scene/87820bbdf1f3f3.html#f23)

Модификаторы `const`

Возвращает `one_way_collision_margin` владельца фигуры, идентифицированного заданным `owner_id`.

<a id="entry-9c47b4e3a76b22"></a>

### `get_shape_owners() → PackedInt32Array`

[collision_object_2d.cpp, строка 400](../source/scene/87820bbdf1f3f3.html#f25)

Возвращает [Array](type-Array.md) идентификаторов `owner_id`. Вы можете использовать эти идентификаторы в других методах, которые принимают `owner_id` в качестве аргумента.

<a id="entry-3f1e1c7ce6e82f"></a>

### `is_shape_owner_disabled(owner_id: int) → bool`

[collision_object_2d.cpp, строка 334](../source/scene/87820bbdf1f3f3.html#f18)

Модификаторы `const`

Если `true`, владелец фигуры и его фигуры отключены.

<a id="entry-cfc16fec1ec5b9"></a>

### `is_shape_owner_one_way_collision_enabled(owner_id: int) → bool`

[collision_object_2d.cpp, строка 354](../source/scene/87820bbdf1f3f3.html#f20)

Модификаторы `const`

Возвращает `true`, если столкновения для владельца фигуры, происходящие из этого [CollisionObject2D](type-CollisionObject2D.md), не будут сообщаться о столкновениях с [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-da2d7f44979fad"></a>

### `remove_shape_owner(owner_id: int) → void`

[collision_object_2d.cpp, строка 312](../source/scene/87820bbdf1f3f3.html#f16)

Удаляет указанного владельца фигуры.

<a id="entry-7649d7348af315"></a>

### `set_collision_layer_value(layer_number: int, value: bool) → void`

[collision_object_2d.cpp, строка 169](../source/scene/87820bbdf1f3f3.html#f5)

На основе `value` включает или отключает указанный слой в `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[collision_object_2d.cpp, строка 187](../source/scene/87820bbdf1f3f3.html#f7)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

<a id="entry-06ac0fe77d6b78"></a>

### `shape_find_owner(shape_index: int) → int`

[collision_object_2d.cpp, строка 512](../source/scene/87820bbdf1f3f3.html#f36)

Модификаторы `const`

Возвращает `owner_id` заданной фигуры.

<a id="entry-081be43c345fa6"></a>

### `shape_owner_add_shape(owner_id: int, shape: Shape2D) → void`

[collision_object_2d.cpp, строка 442](../source/scene/87820bbdf1f3f3.html#f30)

Добавляет [Shape2D](type-Shape2D.md) к владельцу фигуры.

<a id="entry-5d0f97fc216062"></a>

### `shape_owner_clear_shapes(owner_id: int) → void`

[collision_object_2d.cpp, строка 504](../source/scene/87820bbdf1f3f3.html#f35)

Удаляет все фигуры у владельца фигуры.

<a id="entry-61f84af48202b3"></a>

### `shape_owner_get_owner(owner_id: int) → Object`

[collision_object_2d.cpp, строка 436](../source/scene/87820bbdf1f3f3.html#f29)

Модификаторы `const`

Возвращает родительский объект указанного владельца фигуры.

<a id="entry-8578a1fb78bf9d"></a>

### `shape_owner_get_shape(owner_id: int, shape_id: int) → Shape2D`

[collision_object_2d.cpp, строка 466](../source/scene/87820bbdf1f3f3.html#f32)

Модификаторы `const`

Возвращает [Shape2D](type-Shape2D.md) с указанным идентификатором от указанного владельца фигуры.

<a id="entry-1b8d01b40947c2"></a>

### `shape_owner_get_shape_count(owner_id: int) → int`

[collision_object_2d.cpp, строка 460](../source/scene/87820bbdf1f3f3.html#f31)

Модификаторы `const`

Возвращает количество фигур, содержащихся в заданном владельце фигуры.

<a id="entry-2fc3514cbc7a85"></a>

### `shape_owner_get_shape_index(owner_id: int, shape_id: int) → int`

[collision_object_2d.cpp, строка 473](../source/scene/87820bbdf1f3f3.html#f33)

Модификаторы `const`

Возвращает дочерний индекс [Shape2D](type-Shape2D.md) с указанным идентификатором от указанного владельца фигуры.

<a id="entry-889f700869b24d"></a>

### `shape_owner_get_transform(owner_id: int) → Transform2D`

[collision_object_2d.cpp, строка 430](../source/scene/87820bbdf1f3f3.html#f28)

Модификаторы `const`

Возвращает [Transform2D](type-Transform2D.md) владельца фигуры.

<a id="entry-fa9ef869a7e0b6"></a>

### `shape_owner_remove_shape(owner_id: int, shape_id: int) → void`

[collision_object_2d.cpp, строка 480](../source/scene/87820bbdf1f3f3.html#f34)

Удаляет фигуру у указанного владельца фигуры.

<a id="entry-c64262774258df"></a>

### `shape_owner_set_disabled(owner_id: int, disabled: bool) → void`

[collision_object_2d.cpp, строка 320](../source/scene/87820bbdf1f3f3.html#f17)

Если `true`, отключает владельца данной фигуры.

<a id="entry-fe69753536e022"></a>

### `shape_owner_set_one_way_collision(owner_id: int, enable: bool) → void`

[collision_object_2d.cpp, строка 340](../source/scene/87820bbdf1f3f3.html#f19)

Если `enable` имеет значение `true`, столкновения для владельца фигуры, происходящие от этого [CollisionObject2D](type-CollisionObject2D.md), не будут сообщаться о столкновениях с [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-2c9b511aee847c"></a>

### `shape_owner_set_one_way_collision_direction(owner_id: int, direction: Vector2) → void`

[collision_object_2d.cpp, строка 374](../source/scene/87820bbdf1f3f3.html#f22)

Устанавливает параметр `one_way_collision_direction` владельца фигуры, идентифицированного заданным параметром `owner_id`, равным `direction`.

<a id="entry-de448ab010145a"></a>

### `shape_owner_set_one_way_collision_margin(owner_id: int, margin: float) → void`

[collision_object_2d.cpp, строка 360](../source/scene/87820bbdf1f3f3.html#f21)

Устанавливает `one_way_collision_margin` владельца фигуры, идентифицированного заданным `owner_id`, на `margin` пикселей.

<a id="entry-5599dd83b74ebc"></a>

### `shape_owner_set_transform(owner_id: int, transform: Transform2D) → void`

[collision_object_2d.cpp, строка 415](../source/scene/87820bbdf1f3f3.html#f27)

Устанавливает [Transform2D](type-Transform2D.md) для данного владельца фигуры.

## Свойства

<a id="entry-21af4aaa5736c1"></a>

### `collision_layer`

Тип `int` · Запись `set_collision_layer` · Чтение `get_collision_layer` · По умолчанию `1`

Физические слои, в которых находится CollisionObject2D. Объекты столкновений могут существовать в одном или нескольких из 32 различных слоев. См. также `collision_mask`.
**Примечание:** Объект A может обнаружить контакт с объектом B, только если объект B находится в любом из слоев, которые сканирует объект A. См. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации для получения дополнительной информации.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Физические слои, которые сканирует CollisionObject2D. Объекты столкновений могут сканировать один или несколько из 32 различных слоев. См. также `collision_layer`.
**Примечание:** Объект A может обнаружить контакт с объектом B, только если объект B находится в любом из слоев, которые сканирует объект A. См. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации для получения дополнительной информации.

<a id="entry-f1b78471c15461"></a>

### `collision_priority`

Тип `float` · Запись `set_collision_priority` · Чтение `get_collision_priority` · По умолчанию `1.0`

Приоритет, используемый для решения столкновений при возникновении проникновения. Чем выше приоритет, тем ниже будет проникновение в объект. Это может быть использовано, например, для предотвращения прорыва игрока через границы уровня.

<a id="entry-1d1806854e8269"></a>

### `disable_mode`

Тип `int` · Запись `set_disable_mode` · Чтение `get_disable_mode` · Перечисление `CollisionObject2D.DisableMode` · По умолчанию `0`

Определяет поведение в физике, когда `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`.

<a id="entry-398c12f92eb70c"></a>

### `input_pickable`

Тип `bool` · Запись `set_pickable` · Чтение `is_pickable` · По умолчанию `true`

Если `true`, этот объект можно выбрать. Можно выбрать, обнаружив вход/выход указателя мыши, и если мышь находится внутри него, сообщать о событиях ввода. Требуется установить хотя бы один бит `collision_layer`.

## Сигналы

<a id="entry-bf6b6be40019e3"></a>

### `input_event(viewport: Node, event: InputEvent, shape_idx: int)`

Вызывается при возникновении события ввода. Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Подробности см. в `_input_event`.

<a id="entry-514c79594df1d8"></a>

### `mouse_entered()`

Выдается, когда указатель мыши входит в любую из фигур этого объекта. Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Обратите внимание, что перемещение между различными фигурами в пределах одного [CollisionObject2D](type-CollisionObject2D.md) не приведет к выдаче этого сигнала.
**Примечание:** Из-за отсутствия непрерывного обнаружения столкновений этот сигнал может не выдаваться в ожидаемом порядке, если мышь движется достаточно быстро, а область [CollisionObject2D](type-CollisionObject2D.md) мала. Этот сигнал также может не выдаваться, если другой [CollisionObject2D](type-CollisionObject2D.md) перекрывает рассматриваемый [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-ce0c850cc7e6b2"></a>

### `mouse_exited()`

Выдается, когда указатель мыши покидает все формы этого объекта. Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Обратите внимание, что перемещение между различными формами в пределах одного [CollisionObject2D](type-CollisionObject2D.md) не приведет к выдаче этого сигнала.
**Примечание:** Из-за отсутствия непрерывного обнаружения столкновений этот сигнал может не выдаваться в ожидаемом порядке, если мышь движется достаточно быстро, а область [CollisionObject2D](type-CollisionObject2D.md) мала. Этот сигнал также может не выдаваться, если другой [CollisionObject2D](type-CollisionObject2D.md) перекрывает рассматриваемый [CollisionObject2D](type-CollisionObject2D.md).

<a id="entry-b4a5b3bf86a553"></a>

### `mouse_shape_entered(shape_idx: int)`

Вызывается, когда указатель мыши входит в любую из фигур этого объекта или перемещается из одной фигуры в другую. `shape_idx` — это дочерний индекс вновь введенного [Shape2D](type-Shape2D.md). Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`.

<a id="entry-29e896e6e1e72a"></a>

### `mouse_shape_exited(shape_idx: int)`

Вызывается, когда указатель мыши покидает любую из фигур этого объекта. `shape_idx` — это дочерний индекс выведенного [Shape2D](type-Shape2D.md). Требует, чтобы `input_pickable` был `true` и был установлен хотя бы один бит `collision_layer`.

## Константы и перечисления

<a id="entry-f550b44849597c"></a>

### `DISABLE_MODE_REMOVE`

Значение `0` · Перечисление `DisableMode`

Когда `Node.process_mode` установлен на `Node.PROCESS_MODE_DISABLED`, удалить из симуляции физики, чтобы остановить все физические взаимодействия с этим [CollisionObject2D](type-CollisionObject2D.md).
Автоматически повторно добавляется в симуляцию физики, когда [Node](type-Node.md) обрабатывается снова.

<a id="entry-0634c2261fb898"></a>

### `DISABLE_MODE_MAKE_STATIC`

Значение `1` · Перечисление `DisableMode`

Когда `Node.process_mode` установлен на `Node.PROCESS_MODE_DISABLED`, сделайте тело статичным. Не влияет на [Area2D](type-Area2D.md). [PhysicsBody2D](type-PhysicsBody2D.md) не может быть подвержен воздействию сил или других тел, пока он статичен.
Автоматически верните [PhysicsBody2D](type-PhysicsBody2D.md) в исходный режим, когда [Node](type-Node.md) обрабатывается снова.

<a id="entry-fe1a9454503fc5"></a>

### `DISABLE_MODE_KEEP_ACTIVE`

Значение `2` · Перечисление `DisableMode`

Если `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`, это не влияет на физическую симуляцию.

## Дополнительные методы в дампе Windows

<a id="entry-78bc4c93ff9a42"></a>

### `set_collision_layer(layer: int) → void`

[collision_object_2d.cpp, строка 143](../source/scene/87820bbdf1f3f3.html#f1)

Записывает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62cc84f405b740"></a>

### `get_collision_layer() → int`

[collision_object_2d.cpp, строка 152](../source/scene/87820bbdf1f3f3.html#f2)

Возвращает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[collision_object_2d.cpp, строка 156](../source/scene/87820bbdf1f3f3.html#f3)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[collision_object_2d.cpp, строка 165](../source/scene/87820bbdf1f3f3.html#f4)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0de284fe209dff"></a>

### `set_collision_priority(priority: float) → void`

[collision_object_2d.cpp, строка 205](../source/scene/87820bbdf1f3f3.html#f9)

Записывает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a001a2604c51e4"></a>

### `get_collision_priority() → float`

[collision_object_2d.cpp, строка 212](../source/scene/87820bbdf1f3f3.html#f10)

Возвращает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e172a7bea8a76c"></a>

### `set_disable_mode(mode: enum::CollisionObject2D.DisableMode) → void`

[collision_object_2d.cpp, строка 216](../source/scene/87820bbdf1f3f3.html#f11)

Записывает значение свойства `disable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fe641d43061fe0"></a>

### `get_disable_mode() → enum::CollisionObject2D.DisableMode`

[collision_object_2d.cpp, строка 236](../source/scene/87820bbdf1f3f3.html#f12)

Возвращает значение свойства `disable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e0fba3c0c4fe0"></a>

### `set_pickable(enabled: bool) → void`

[collision_object_2d.cpp, строка 527](../source/scene/87820bbdf1f3f3.html#f37)

Записывает значение свойства `input_pickable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-12e1f2cea64063"></a>

### `is_pickable() → bool`

[collision_object_2d.cpp, строка 536](../source/scene/87820bbdf1f3f3.html#f38)

Возвращает значение свойства `input_pickable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/collision_object_2d.cpp](../source/scene/87820bbdf1f3f3.html)
- [scene/2d/physics/collision_object_2d.h](../source/scene/915493f30989d0.html)
