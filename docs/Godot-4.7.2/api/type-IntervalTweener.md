# IntervalTweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Tweener](type-Tweener.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/IntervalTweener.xml)

Создает интервал простоя в анимации [Tween](type-Tween.md).

[IntervalTweener](type-IntervalTweener.md) используется для создания задержек в последовательности промежуточных кадров. Для получения дополнительной информации об использовании см. `Tween.tween_interval`.
**Примечание:** `Tween.tween_interval` — единственный правильный способ создания [IntervalTweener](type-IntervalTweener.md). Любой [IntervalTweener](type-IntervalTweener.md), созданный вручную, не будет работать правильно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
