# CollisionObject3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CollisionObject3D.xml)

Абстрактный базовый класс для трехмерных физических объектов.

Абстрактный базовый класс для 3D-физических объектов. [CollisionObject3D](type-CollisionObject3D.md) может содержать любое количество [Shape3D](type-Shape3D.md) для столкновения. Каждая форма должна быть назначена *владельцу формы*. Владельцы формы не являются узлами и не отображаются в редакторе, но доступны через код с использованием методов `shape_owner_*`.
**Предупреждение:** При неравномерном масштабе этот узел, скорее всего, будет вести себя не так, как ожидалось. Рекомендуется сохранить его масштаб одинаковым по всем осям и вместо этого настроить его форму(ы) столкновения.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-5c602a29881f44"></a>

### `_input_event(camera: Camera3D, event: InputEvent, event_position: Vector3, normal: Vector3, shape_idx: int) → void`

Модификаторы `virtual`

Получает необработанные [InputEvent](type-InputEvent.md). `event_position` — это местоположение указателя мыши в мировом пространстве на поверхности фигуры с индексом `shape_idx`, а `normal` — это вектор нормали поверхности в этой точке. Подключитесь к сигналу `input_event`, чтобы легко получить эти события.
**Примечание:** `_input_event` требует, чтобы `input_ray_pickable` был `true` и был установлен хотя бы один бит `collision_layer`.

<a id="entry-a1b95988b85d29"></a>

### `_mouse_enter() → void`

[collision_object_3d.cpp, строка 302](../source/scene/e9e5a7fe945309.html#f16)

Модификаторы `virtual`

Вызывается, когда указатель мыши входит в любую из фигур этого объекта. Требует, чтобы `input_ray_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Обратите внимание, что перемещение между различными фигурами в пределах одного [CollisionObject3D](type-CollisionObject3D.md) не приведет к вызову этой функции.

<a id="entry-62c9a9988e6fec"></a>

### `_mouse_exit() → void`

[collision_object_3d.cpp, строка 307](../source/scene/e9e5a7fe945309.html#f17)

Модификаторы `virtual`

Вызывается, когда указатель мыши покидает все формы этого объекта. Требует, чтобы `input_ray_pickable` был `true` и был установлен хотя бы один бит `collision_layer`. Обратите внимание, что перемещение между различными формами в пределах одного [CollisionObject3D](type-CollisionObject3D.md) не приведет к вызову этой функции.

<a id="entry-62c92cc2d8b8c6"></a>

### `create_shape_owner(owner: Object) → int`

[collision_object_3d.cpp, строка 524](../source/scene/e9e5a7fe945309.html#f32)

Создает нового владельца формы для данного объекта. Возвращает `owner_id` нового владельца для дальнейшего использования.

<a id="entry-ad2771b99ac719"></a>

### `get_collision_layer_value(layer_number: int) → bool`

[collision_object_3d.cpp, строка 183](../source/scene/e9e5a7fe945309.html#f6)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-fdf8af2c3b5c0d"></a>

### `get_collision_mask_value(layer_number: int) → bool`

[collision_object_3d.cpp, строка 201](../source/scene/e9e5a7fe945309.html#f8)

Модификаторы `const`

Возвращает, включен ли указанный слой `collision_mask`, учитывая `layer_number` от 1 до 32.

<a id="entry-4824f8ab28bb94"></a>

### `get_rid() → RID`

[collision_object_3d.h, строка 177](../source/scene/e902797ae75344.html#f2)

Модификаторы `const`

Возвращает [RID](type-RID.md) объекта.

<a id="entry-9c47b4e3a76b22"></a>

### `get_shape_owners() → PackedInt32Array`

[collision_object_3d.cpp, строка 574](../source/scene/e9e5a7fe945309.html#f36)

Возвращает [Array](type-Array.md) идентификаторов `owner_id`. Вы можете использовать эти идентификаторы в других методах, которые принимают `owner_id` в качестве аргумента.

<a id="entry-3f1e1c7ce6e82f"></a>

### `is_shape_owner_disabled(owner_id: int) → bool`

[collision_object_3d.cpp, строка 568](../source/scene/e9e5a7fe945309.html#f35)

Модификаторы `const`

Если `true`, владелец фигуры и его фигуры отключены.

<a id="entry-da2d7f44979fad"></a>

### `remove_shape_owner(owner_id: int) → void`

[collision_object_3d.cpp, строка 541](../source/scene/e9e5a7fe945309.html#f33)

Удаляет указанного владельца фигуры.

<a id="entry-7649d7348af315"></a>

### `set_collision_layer_value(layer_number: int, value: bool) → void`

[collision_object_3d.cpp, строка 171](../source/scene/e9e5a7fe945309.html#f5)

На основе `value` включает или отключает указанный слой в `collision_layer`, учитывая `layer_number` от 1 до 32.

<a id="entry-d679c230eb003a"></a>

### `set_collision_mask_value(layer_number: int, value: bool) → void`

[collision_object_3d.cpp, строка 189](../source/scene/e9e5a7fe945309.html#f7)

На основе `value` включает или отключает указанный слой в `collision_mask` при заданном `layer_number` от 1 до 32.

<a id="entry-06ac0fe77d6b78"></a>

### `shape_find_owner(shape_index: int) → int`

[collision_object_3d.cpp, строка 703](../source/scene/e9e5a7fe945309.html#f47)

Модификаторы `const`

Возвращает `owner_id` заданной фигуры.

<a id="entry-ba3754c6cc7d49"></a>

### `shape_owner_add_shape(owner_id: int, shape: Shape3D) → void`

[collision_object_3d.cpp, строка 616](../source/scene/e9e5a7fe945309.html#f41)

Добавляет [Shape3D](type-Shape3D.md) к владельцу фигуры.

<a id="entry-5d0f97fc216062"></a>

### `shape_owner_clear_shapes(owner_id: int) → void`

[collision_object_3d.cpp, строка 693](../source/scene/e9e5a7fe945309.html#f46)

Удаляет все фигуры у владельца фигуры.

<a id="entry-61f84af48202b3"></a>

### `shape_owner_get_owner(owner_id: int) → Object`

[collision_object_3d.cpp, строка 610](../source/scene/e9e5a7fe945309.html#f40)

Модификаторы `const`

Возвращает родительский объект указанного владельца фигуры.

<a id="entry-549372520ccc3d"></a>

### `shape_owner_get_shape(owner_id: int, shape_id: int) → Shape3D`

[collision_object_3d.cpp, строка 644](../source/scene/e9e5a7fe945309.html#f43)

Модификаторы `const`

Возвращает [Shape3D](type-Shape3D.md) с указанным идентификатором от указанного владельца фигуры.

<a id="entry-1b8d01b40947c2"></a>

### `shape_owner_get_shape_count(owner_id: int) → int`

[collision_object_3d.cpp, строка 638](../source/scene/e9e5a7fe945309.html#f42)

Модификаторы `const`

Возвращает количество фигур, содержащихся в заданном владельце фигуры.

<a id="entry-2fc3514cbc7a85"></a>

### `shape_owner_get_shape_index(owner_id: int, shape_id: int) → int`

[collision_object_3d.cpp, строка 651](../source/scene/e9e5a7fe945309.html#f44)

Модификаторы `const`

Возвращает дочерний индекс [Shape3D](type-Shape3D.md) с указанным идентификатором от указанного владельца фигуры.

<a id="entry-c9b725a2fe4a81"></a>

### `shape_owner_get_transform(owner_id: int) → Transform3D`

[collision_object_3d.cpp, строка 604](../source/scene/e9e5a7fe945309.html#f39)

Модификаторы `const`

Возвращает [Transform3D](type-Transform3D.md) владельца фигуры.

<a id="entry-fa9ef869a7e0b6"></a>

### `shape_owner_remove_shape(owner_id: int, shape_id: int) → void`

[collision_object_3d.cpp, строка 658](../source/scene/e9e5a7fe945309.html#f45)

Удаляет фигуру у указанного владельца фигуры.

<a id="entry-c64262774258df"></a>

### `shape_owner_set_disabled(owner_id: int, disabled: bool) → void`

[collision_object_3d.cpp, строка 549](../source/scene/e9e5a7fe945309.html#f34)

Если `true`, отключает владельца данной фигуры.

<a id="entry-6a090e3096cb40"></a>

### `shape_owner_set_transform(owner_id: int, transform: Transform3D) → void`

[collision_object_3d.cpp, строка 589](../source/scene/e9e5a7fe945309.html#f38)

Устанавливает [Transform3D](type-Transform3D.md) для данного владельца формы.

## Свойства

<a id="entry-21af4aaa5736c1"></a>

### `collision_layer`

Тип `int` · Запись `set_collision_layer` · Чтение `get_collision_layer` · По умолчанию `1`

Физические слои, в которых находится CollisionObject3D ****. Объекты столкновений могут существовать в одном или нескольких из 32 различных слоев. См. также `collision_mask`.
**Примечание:** Объект A может обнаружить контакт с объектом B, только если объект B находится в любом из слоев, которые сканирует объект A. См. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации для получения дополнительной информации.

<a id="entry-ff21bb380e3399"></a>

### `collision_mask`

Тип `int` · Запись `set_collision_mask` · Чтение `get_collision_mask` · По умолчанию `1`

Слои физики этот CollisionObject3D **сканирует**. Объекты столкновений могут сканировать один или несколько из 32 различных слоев. См. также `collision_layer`.
**Примечание:** Объект A может обнаружить контакт с объектом B, только если объект B находится в любом из слоев, которые сканирует объект A. См. [Слои и маски столкновений](../manual/tutorials/physics/physics_introduction.html#collision-layers-and-masks) в документации для получения дополнительной информации.

<a id="entry-f1b78471c15461"></a>

### `collision_priority`

Тип `float` · Запись `set_collision_priority` · Чтение `get_collision_priority` · По умолчанию `1.0`

Приоритет, используемый для решения столкновений при возникновении проникновения. Чем выше приоритет, тем ниже будет проникновение в объект. Это может быть использовано, например, для предотвращения прорыва игрока через границы уровня.

<a id="entry-1d1806854e8269"></a>

### `disable_mode`

Тип `int` · Запись `set_disable_mode` · Чтение `get_disable_mode` · Перечисление `CollisionObject3D.DisableMode` · По умолчанию `0`

Определяет поведение в физике, когда `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`.

<a id="entry-f878c3dceff0bc"></a>

### `input_capture_on_drag`

Тип `bool` · Запись `set_capture_input_on_drag` · Чтение `get_capture_input_on_drag` · По умолчанию `false`

Если `true`, [CollisionObject3D](type-CollisionObject3D.md) продолжит получать входные события при перемещении мыши по его фигуре.

<a id="entry-dcaee2bd880bd8"></a>

### `input_ray_pickable`

Тип `bool` · Запись `set_ray_pickable` · Чтение `is_ray_pickable` · По умолчанию `true`

Если `true`, этот объект можно выбрать. Можно выбрать, обнаружив вход/выход указателя мыши, и если мышь находится внутри него, сообщать о событиях ввода. Требуется установить хотя бы один бит `collision_layer`.

## Сигналы

<a id="entry-d8f5a3f3b2d6af"></a>

### `input_event(camera: Node, event: InputEvent, event_position: Vector3, normal: Vector3, shape_idx: int)`

Генерируется, когда объект получает необработанное [InputEvent](type-InputEvent.md). `event_position` — это местоположение указателя мыши в мировом пространстве на поверхности фигуры с индексом `shape_idx`, а `normal` — это вектор нормали поверхности в этой точке.

<a id="entry-514c79594df1d8"></a>

### `mouse_entered()`

Выдается, когда указатель мыши входит в любую из форм этого объекта. Требует, чтобы `input_ray_pickable` был `true` и был установлен хотя бы один бит `collision_layer`.
**Примечание:** Из-за отсутствия непрерывного обнаружения столкновений этот сигнал может не выдаваться в ожидаемом порядке, если мышь движется достаточно быстро, а область [CollisionObject3D](type-CollisionObject3D.md) мала. Этот сигнал также может не выдаваться, если другой [CollisionObject3D](type-CollisionObject3D.md) перекрывает рассматриваемый [CollisionObject3D](type-CollisionObject3D.md).

<a id="entry-ce0c850cc7e6b2"></a>

### `mouse_exited()`

Выдается, когда указатель мыши выходит за пределы всех форм этого объекта. Требует, чтобы `input_ray_pickable` был `true` и был установлен хотя бы один бит `collision_layer`.
**Примечание:** Из-за отсутствия непрерывного обнаружения столкновений этот сигнал может не выдаваться в ожидаемом порядке, если мышь движется достаточно быстро, а область [CollisionObject3D](type-CollisionObject3D.md) мала. Этот сигнал также может не выдаваться, если другой [CollisionObject3D](type-CollisionObject3D.md) перекрывает рассматриваемый [CollisionObject3D](type-CollisionObject3D.md).

## Константы и перечисления

<a id="entry-f550b44849597c"></a>

### `DISABLE_MODE_REMOVE`

Значение `0` · Перечисление `DisableMode`

Когда `Node.process_mode` установлен на `Node.PROCESS_MODE_DISABLED`, удалить из моделирования физики, чтобы остановить все физические взаимодействия с этим [CollisionObject3D](type-CollisionObject3D.md).
Автоматически повторно добавляется в моделирование физики, когда [Node](type-Node.md) обрабатывается снова.

<a id="entry-0634c2261fb898"></a>

### `DISABLE_MODE_MAKE_STATIC`

Значение `1` · Перечисление `DisableMode`

Когда `Node.process_mode` установлен на `Node.PROCESS_MODE_DISABLED`, сделайте тело статичным. Не влияет на [Area3D](type-Area3D.md). [PhysicsBody3D](type-PhysicsBody3D.md) не может быть подвержен воздействию сил или других тел, пока он статичен.
Автоматически верните [PhysicsBody3D](type-PhysicsBody3D.md) в исходный режим, когда [Node](type-Node.md) обрабатывается снова.

<a id="entry-fe1a9454503fc5"></a>

### `DISABLE_MODE_KEEP_ACTIVE`

Значение `2` · Перечисление `DisableMode`

Если `Node.process_mode` установлен в `Node.PROCESS_MODE_DISABLED`, это не влияет на физическую симуляцию.

## Дополнительные методы в дампе Windows

<a id="entry-78bc4c93ff9a42"></a>

### `set_collision_layer(layer: int) → void`

[collision_object_3d.cpp, строка 145](../source/scene/e9e5a7fe945309.html#f1)

Записывает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-62cc84f405b740"></a>

### `get_collision_layer() → int`

[collision_object_3d.cpp, строка 154](../source/scene/e9e5a7fe945309.html#f2)

Возвращает значение свойства `collision_layer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-50deeaf2deeb85"></a>

### `set_collision_mask(mask: int) → void`

[collision_object_3d.cpp, строка 158](../source/scene/e9e5a7fe945309.html#f3)

Записывает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-878622bdfe09f1"></a>

### `get_collision_mask() → int`

[collision_object_3d.cpp, строка 167](../source/scene/e9e5a7fe945309.html#f4)

Возвращает значение свойства `collision_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0de284fe209dff"></a>

### `set_collision_priority(priority: float) → void`

[collision_object_3d.cpp, строка 207](../source/scene/e9e5a7fe945309.html#f9)

Записывает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a001a2604c51e4"></a>

### `get_collision_priority() → float`

[collision_object_3d.cpp, строка 214](../source/scene/e9e5a7fe945309.html#f10)

Возвращает значение свойства `collision_priority`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-655e091140f09f"></a>

### `set_disable_mode(mode: enum::CollisionObject3D.DisableMode) → void`

[collision_object_3d.cpp, строка 218](../source/scene/e9e5a7fe945309.html#f11)

Записывает значение свойства `disable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9a95deb738f5a"></a>

### `get_disable_mode() → enum::CollisionObject3D.DisableMode`

[collision_object_3d.cpp, строка 238](../source/scene/e9e5a7fe945309.html#f12)

Возвращает значение свойства `disable_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-deddc5811710bb"></a>

### `set_ray_pickable(ray_pickable: bool) → void`

[collision_object_3d.cpp, строка 457](../source/scene/e9e5a7fe945309.html#f29)

Записывает значение свойства `input_ray_pickable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d24bf8d91d403"></a>

### `is_ray_pickable() → bool`

[collision_object_3d.cpp, строка 462](../source/scene/e9e5a7fe945309.html#f30)

Возвращает значение свойства `input_ray_pickable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8113d5cfd4c8bd"></a>

### `set_capture_input_on_drag(enable: bool) → void`

[collision_object_3d.cpp, строка 732](../source/scene/e9e5a7fe945309.html#f49)

Записывает значение свойства `input_capture_on_drag`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bbe05858f519c5"></a>

### `get_capture_input_on_drag() → bool`

[collision_object_3d.cpp, строка 736](../source/scene/e9e5a7fe945309.html#f50)

Возвращает значение свойства `input_capture_on_drag`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/collision_object_3d.cpp](../source/scene/e9e5a7fe945309.html)
- [scene/3d/physics/collision_object_3d.h](../source/scene/e902797ae75344.html)
