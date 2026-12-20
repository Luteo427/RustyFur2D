# AnimatableBody2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StaticBody2D](type-StaticBody2D.md) → [PhysicsBody2D](type-PhysicsBody2D.md) → [CollisionObject2D](type-CollisionObject2D.md) → [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimatableBody2D.xml)

Двумерное физическое тело, которое не перемещается под действием внешних сил. При перемещении вручную оно влияет на другие тела на своем пути.

Анимируемое 2D физическое тело. Его нельзя перемещать внешними силами или контактами, но можно перемещать вручную другими способами, такими как код, [AnimationMixer](type-AnimationMixer.md)s (с `AnimationMixer.callback_mode_process` установленным на `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`) и [RemoteTransform2D](type-RemoteTransform2D.md).
Когда [AnimatableBody2D](type-AnimatableBody2D.md) перемещается, его линейная и угловая скорости оцениваются и используются для воздействия на другие физические тела на его пути. Это делает его полезным для перемещения платформ, дверей и других движущихся объектов.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)

## Свойства

<a id="entry-47afac68db34df"></a>

### `sync_to_physics`

Тип `bool` · Запись `set_sync_to_physics` · Чтение `is_sync_to_physics_enabled` · По умолчанию `true`

Если `true`, движение тела будет синхронизировано с физическим кадром. Это полезно при анимации движения через [AnimationPlayer](type-AnimationPlayer.md), например, на движущихся платформах. **Не** используйте вместе с `PhysicsBody2D.move_and_collide`.

## Дополнительные методы в дампе Windows

<a id="entry-9e2f7eb4ff6a0c"></a>

### `set_sync_to_physics(enable: bool) → void`

[animatable_body_2d.cpp, строка 37](../source/scene/96682a9c3bf6b9.html#f0)

Записывает значение свойства `sync_to_physics`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03ea0f72aa9844"></a>

### `is_sync_to_physics_enabled() → bool`

[animatable_body_2d.cpp, строка 47](../source/scene/96682a9c3bf6b9.html#f1)

Возвращает значение свойства `sync_to_physics`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/physics/animatable_body_2d.cpp](../source/scene/96682a9c3bf6b9.html)
