# AnimationRootNode

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationRootNode.xml)

Базовый класс для [AnimationNode](type-AnimationNode.md), которые содержат одну или несколько составных анимаций. Обычно используется для `AnimationTree.tree_root`.

[AnimationRootNode](type-AnimationRootNode.md) — это базовый класс для [AnimationNode](type-AnimationNode.md), которые содержат полную анимацию. Полная анимация относится к выходу [AnimationNodeOutput](type-AnimationNodeOutput.md) в [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md) или выходу другого [AnimationRootNode](type-AnimationRootNode.md). Используется для `AnimationTree.tree_root` или в других [AnimationRootNode](type-AnimationRootNode.md).
Примерами встроенных корневых узлов являются [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md) (позволяет смешивать узлы между собой с использованием различных режимов), [AnimationNodeStateMachine](type-AnimationNodeStateMachine.md) (позволяет настраивать смешивание и переходы между узлами с использованием шаблона конечного автомата), [AnimationNodeBlendSpace2D](type-AnimationNodeBlendSpace2D.md) (позволяет линейное смешивание между **тремя** [AnimationNode](type-AnimationNode.md)-ми), [AnimationNodeBlendSpace1D](type-AnimationNodeBlendSpace1D.md) (позволяет линейное смешивание только между **двумя** [AnimationNode](type-AnimationNode.md)-ми).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Реализация в исходниках

- [scene/animation/animation_tree.cpp](../source/scene/47d98bbc16960a.html)
