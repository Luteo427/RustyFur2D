# PhysicsBody2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PhysicsBody2D.xml)

Абстрактный базовый класс для 2D-игровых объектов, на которые влияет физика.

[PhysicsBody2D](type-PhysicsBody2D.md) — абстрактный базовый класс для 2D-игровых объектов, на которые влияет физика. Все 2D-физические тела наследуются от него.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)

## Методы

<a id="entry-4a9efde4710775"></a>

### `add_collision_exception_with(body: Node) → void`

[physics_body_2d.cpp, строка 162](../source/scene/9985f74febd6a6.html#f7)

Добавляет тело в список тел, с которыми данное тело не может столкнуться.

<a id="entry-2e7b9bf4e23e03"></a>

### `get_collision_exceptions() → PhysicsBody2D[]`

[physics_body_2d.cpp, строка 149](../source/scene/9985f74febd6a6.html#f6)

Возвращает массив узлов, которые были добавлены как исключения столкновений для этого тела.

<a id="entry-4c0884e42dac49"></a>

### `get_gravity() → Vector2`

[physics_body_2d.cpp, строка 143](../source/scene/9985f74febd6a6.html#f5)

Модификаторы `const`

Возвращает вектор гравитации, вычисленный из всех источников, которые могут влиять на тело, включая все переопределения гравитации из узлов [Area2D](type-Area2D.md) и глобальную мировую гравитацию.

<a id="entry-e06893a7f5df5c"></a>

### `move_and_collide(motion: Vector2, test_only: bool = false, safe_margin: float = 0.08, recovery_as_collision: bool = false) → KinematicCollision2D`

[physics_body_2d.cpp, строка 72](../source/scene/9985f74febd6a6.html#f3)

Перемещает тело вдоль вектора `motion`. Чтобы не зависеть от частоты кадров в `Node._physics_process` или `Node._process`, `motion` следует вычислять с помощью `delta`.
Возвращает [KinematicCollision2D](type-KinematicCollision2D.md), который содержит информацию о столкновении при остановке или при касании другого тела по ходу движения.
Если `test_only` равен `true`, тело не движется, но предоставляется информация о возможном столкновении.
`safe_margin` — это дополнительный запас, используемый для восстановления после столкновения (см. `CharacterBody2D.safe_margin` для получения более подробной информации).
Если `recovery_as_collision` равен `true`, любое отклонение от фазы восстановления также сообщается как столкновение; это используется, например, [CharacterBody2D](type-CharacterBody2D.md) для улучшения обнаружения пола во время привязки к полу.

<a id="entry-ceca90e0620e0c"></a>

### `remove_collision_exception_with(body: Node) → void`

[physics_body_2d.cpp, строка 169](../source/scene/9985f74febd6a6.html#f8)

Удаляет тело из списка тел, с которыми данное тело не может столкнуться.

<a id="entry-a0bfa91073039b"></a>

### `test_move(from: Transform2D, motion: Vector2, collision: KinematicCollision2D = null, safe_margin: float = 0.08, recovery_as_collision: bool = false) → bool`

[physics_body_2d.cpp, строка 126](../source/scene/9985f74febd6a6.html#f4)

keywords `check, collision, sweep`

Проверяет наличие столкновений без перемещения тела. Чтобы не зависеть от частоты кадров в `Node._physics_process` или `Node._process`, `motion` следует вычислять с помощью `delta`.
Виртуально устанавливает положение, масштаб и поворот узла в соответствии с заданным [Transform2D](type-Transform2D.md), затем пытается переместить тело по вектору `motion`. Возвращает `true`, если столкновение остановит движение тела по всему пути.
`collision` — необязательный объект типа [KinematicCollision2D](type-KinematicCollision2D.md), который содержит дополнительную информацию о столкновении при остановке или при касании другого тела по ходу движения.
`safe_margin` — дополнительный запас, используемый для восстановления при столкновении (подробнее см. в `CharacterBody2D.safe_margin`).
Если `recovery_as_collision` имеет значение `true`, любое отклонение от фазы восстановления также считается столкновением; это полезно для проверки того, будет ли тело *касаться* других тел.

## Свойства

<a id="entry-398c12f92eb70c"></a>

### `input_pickable`

Тип `bool` · Запись `set_pickable` · Чтение `is_pickable` · Переопределяет `CollisionObject2D` · По умолчанию `false`

Свойство унаследовано от [CollisionObject2D](type-CollisionObject2D.md). Здесь приведено значение для PhysicsBody2D.

Если `true`, этот объект можно выбрать. Можно выбрать, обнаружив вход/выход указателя мыши, и если мышь находится внутри него, сообщать о событиях ввода. Требуется установить хотя бы один бит `collision_layer`.

## Реализация в исходниках

- [scene/2d/physics/physics_body_2d.cpp](../source/scene/9985f74febd6a6.html)
