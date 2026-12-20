# FABRIK3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [IterateIK3D](type-IterateIK3D.md) → [ChainIK3D](type-ChainIK3D.md) → [IKModifier3D](type-IKModifier3D.md) → [SkeletonModifier3D](type-SkeletonModifier3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FABRIK3D.xml)

Решатель обратной кинематики для достижения целей вперед и назад на основе положения.

[FABRIK3D](type-FABRIK3D.md) — это обратная кинематика на основе положения, позволяющая точно и аккуратно отслеживать цели. Идеально подходит для простых цепочек без ограничений.
Результирующее вращение вокруг вектора движения всегда будет сохраняться из предыдущей позы.
**Примечание:** Когда цель находится близко к корню, она, как правило, создает зигзагообразные узоры, что приводит к неестественному визуальному движению.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Inverse Kinematics Returns to Godot 4.6 - IKModifier3D](https://godotengine.org/article/inverse-kinematics-returns-to-godot-4-6/#ikmodifier3d-and-7-child-classes)

## Реализация в исходниках

- [scene/3d/fabr_ik_3d.cpp](../source/scene/3df050b60e75cb.html)
