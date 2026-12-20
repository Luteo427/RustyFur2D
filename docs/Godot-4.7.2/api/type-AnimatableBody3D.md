# AnimatableBody3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StaticBody3D](type-StaticBody3D.md) → [PhysicsBody3D](type-PhysicsBody3D.md) → [CollisionObject3D](type-CollisionObject3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimatableBody3D.xml)

Физическое тело 3D, которое не может быть перемещено внешними силами. При перемещении вручную оно влияет на другие тела на своем пути.

Анимируемое физическое тело 3D. Его нельзя перемещать внешними силами или контактами, но можно перемещать вручную другими способами, такими как код, [AnimationMixer](type-AnimationMixer.md)s (с `AnimationMixer.callback_mode_process` установленным на `AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_PHYSICS`) и [RemoteTransform3D](type-RemoteTransform3D.md).
При перемещении [AnimatableBody3D](type-AnimatableBody3D.md) его линейная и угловая скорости оцениваются и используются для воздействия на другие физические тела на его пути. Это делает его полезным для перемещения платформ, дверей и других движущихся объектов.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Physics introduction](../manual/tutorials/physics/physics_introduction.html)
- [Troubleshooting physics issues](../manual/tutorials/physics/troubleshooting_physics_issues.html)
- [3D Physics Tests Demo](https://godotengine.org/asset-library/asset/2747)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Свойства

<a id="entry-47afac68db34df"></a>

### `sync_to_physics`

Тип `bool` · Запись `set_sync_to_physics` · Чтение `is_sync_to_physics_enabled` · По умолчанию `true`

Если `true`, движение тела будет синхронизировано с физическим кадром. Это полезно при анимации движения через [AnimationPlayer](type-AnimationPlayer.md), например, на движущихся платформах. Не **** используйте вместе с `PhysicsBody3D.move_and_collide`.

## Дополнительные методы в дампе Windows

<a id="entry-9e2f7eb4ff6a0c"></a>

### `set_sync_to_physics(enable: bool) → void`

[animatable_body_3d.cpp, строка 45](../source/scene/146472d18d5d87.html#f2)

Записывает значение свойства `sync_to_physics`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03ea0f72aa9844"></a>

### `is_sync_to_physics_enabled() → bool`

[animatable_body_3d.cpp, строка 55](../source/scene/146472d18d5d87.html#f3)

Возвращает значение свойства `sync_to_physics`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/physics/animatable_body_3d.cpp](../source/scene/146472d18d5d87.html)
