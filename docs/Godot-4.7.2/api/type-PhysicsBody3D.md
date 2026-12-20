# PhysicsBody3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CollisionObject3D](type-CollisionObject3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsBody3D.xml)

Абстрактный базовый класс для игровых 3D-объектов, на которые влияет физика.

[PhysicsBody3D](type-PhysicsBody3D.md) — абстрактный базовый класс для 3D-объектов игры, на которые влияет физика. Все 3D-физические тела наследуются от него.
**Предупреждение:** При неравномерном масштабе этот узел, скорее всего, будет вести себя не так, как ожидалось. Рекомендуется сохранять его масштаб одинаковым по всем осям и вместо этого корректировать его форму(ы) столкновения.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)

## Методы

<a id="entry-4a9efde4710775"></a>

### `add_collision_exception_with(body: Node) → void`

[physics_body_3d.cpp, строка 76](../source/scene/3aec2015c2012d.html#f3)

Добавляет тело в список тел, с которыми данное тело не может столкнуться.

<a id="entry-debbaa96a70d9a"></a>

### `get_axis_lock(axis: int) → bool`

[physics_body_3d.cpp, строка 201](../source/scene/3aec2015c2012d.html#f10)

Модификаторы `const`

Аргумент `axis` · Перечисление `PhysicsServer3D.BodyAxis`

Возвращает `true`, если указанная линейная или вращательная `axis` заблокирована.

<a id="entry-ae3834b9d4806e"></a>

### `get_collision_exceptions() → PhysicsBody3D[]`

[physics_body_3d.cpp, строка 63](../source/scene/3aec2015c2012d.html#f2)

Возвращает массив узлов, которые были добавлены как исключения столкновений для этого тела.

<a id="entry-0373018653fd0a"></a>

### `get_gravity() → Vector3`

[physics_body_3d.cpp, строка 186](../source/scene/3aec2015c2012d.html#f8)

Модификаторы `const`

Возвращает вектор гравитации, вычисленный из всех источников, которые могут влиять на тело, включая все переопределения гравитации из узлов [Area3D](type-Area3D.md) и глобальную мировую гравитацию.

<a id="entry-17a1bc5a06b2c5"></a>

### `move_and_collide(motion: Vector3, test_only: bool = false, safe_margin: float = 0.001, recovery_as_collision: bool = false, max_collisions: int = 1) → KinematicCollision3D`

[physics_body_3d.cpp, строка 112](../source/scene/3aec2015c2012d.html#f6)

Перемещает тело вдоль вектора `motion`. Чтобы не зависеть от частоты кадров в `Node._physics_process` или `Node._process`, `motion` следует вычислять с помощью `delta`.
Тело остановится, если столкнется. Возвращает [KinematicCollision3D](type-KinematicCollision3D.md), который содержит информацию о столкновении при остановке или при касании другого тела по ходу движения.
Если `test_only` равен `true`, тело не движется, но предоставляется информация о возможном столкновении.
`safe_margin` — это дополнительный запас, используемый для восстановления после столкновения (см. `CharacterBody3D.safe_margin` для получения более подробной информации).
Если `recovery_as_collision` равен `true`, любое отклонение от фазы восстановления также сообщается как столкновение; это используется, например, от [CharacterBody3D](type-CharacterBody3D.md) для улучшения обнаружения пола во время привязки к полу.
`max_collisions` позволяет получить более одного результата столкновения.

<a id="entry-ceca90e0620e0c"></a>

### `remove_collision_exception_with(body: Node) → void`

[physics_body_3d.cpp, строка 83](../source/scene/3aec2015c2012d.html#f4)

Удаляет тело из списка тел, с которыми данное тело не может столкнуться.

<a id="entry-2f59d615ddf967"></a>

### `set_axis_lock(axis: int, lock: bool) → void`

[physics_body_3d.cpp, строка 192](../source/scene/3aec2015c2012d.html#f9)

Аргумент `axis` · Перечисление `PhysicsServer3D.BodyAxis`

Блокирует или разблокирует указанную линейную или вращательную `axis` в зависимости от значения `lock`.

<a id="entry-9878694d7c9ecd"></a>

### `test_move(from: Transform3D, motion: Vector3, collision: KinematicCollision3D = null, safe_margin: float = 0.001, recovery_as_collision: bool = false, max_collisions: int = 1) → bool`

[physics_body_3d.cpp, строка 168](../source/scene/3aec2015c2012d.html#f7)

keywords `check, collision, sweep`

Проверяет наличие столкновений без перемещения тела. Чтобы не зависеть от частоты кадров в `Node._physics_process` или `Node._process`, `motion` следует вычислять с помощью `delta`.
Виртуально устанавливает положение, масштаб и поворот узла в соответствии с заданным [Transform3D](type-Transform3D.md), затем пытается переместить тело по вектору `motion`. Возвращает `true`, если столкновение остановит движение тела по всему пути.
`collision` — необязательный объект типа [KinematicCollision3D](type-KinematicCollision3D.md), который содержит дополнительную информацию о столкновении при остановке или при касании другого тела по ходу движения.
`safe_margin` — дополнительный запас, используемый для восстановления столкновений (подробнее см. в `CharacterBody3D.safe_margin`).
Если `recovery_as_collision` равен `true`, любое отклонение от фазы восстановления также сообщается как столкновение; это полезно для проверки того, будет ли тело *касаться* других тел. 
`max_collisions` позволяет получить более одного результата столкновения.

## Свойства

<a id="entry-fb0e5fcf9227b3"></a>

### `axis_lock_angular_x`

Тип `bool` · Запись `set_axis_lock` · Чтение `get_axis_lock` · По умолчанию `false`

Зафиксируйте вращение тела по оси X.

<a id="entry-957e7f3440f187"></a>

### `axis_lock_angular_y`

Тип `bool` · Запись `set_axis_lock` · Чтение `get_axis_lock` · По умолчанию `false`

Зафиксируйте вращение тела по оси Y.

<a id="entry-cc39b52814c5f0"></a>

### `axis_lock_angular_z`

Тип `bool` · Запись `set_axis_lock` · Чтение `get_axis_lock` · По умолчанию `false`

Зафиксируйте вращение тела по оси Z.

<a id="entry-79e19bdf9a77fb"></a>

### `axis_lock_linear_x`

Тип `bool` · Запись `set_axis_lock` · Чтение `get_axis_lock` · По умолчанию `false`

Зафиксируйте линейное движение тела по оси X.

<a id="entry-b57a934631ac15"></a>

### `axis_lock_linear_y`

Тип `bool` · Запись `set_axis_lock` · Чтение `get_axis_lock` · По умолчанию `false`

Зафиксируйте линейное движение тела по оси Y.

<a id="entry-eea45b451d37cf"></a>

### `axis_lock_linear_z`

Тип `bool` · Запись `set_axis_lock` · Чтение `get_axis_lock` · По умолчанию `false`

Зафиксируйте линейное движение тела по оси Z.

## Реализация в исходниках

- [scene/3d/physics/physics_body_3d.cpp](../source/scene/3aec2015c2012d.html)
