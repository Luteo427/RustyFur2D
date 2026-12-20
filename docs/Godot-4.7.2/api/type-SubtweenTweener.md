# SubtweenTweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Tweener](type-Tweener.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SubtweenTweener.xml)

Запускает [Tween](type-Tween.md), вложенный в другой [Tween](type-Tween.md).

[SubtweenTweener](type-SubtweenTweener.md) используется для выполнения [Tween](type-Tween.md) как одного шага в последовательности, определенной другим [Tween](type-Tween.md). См. `Tween.tween_subtween` для получения дополнительной информации об использовании.
**Примечание:** `Tween.tween_subtween` — единственный правильный способ создания [SubtweenTweener](type-SubtweenTweener.md). Любой [SubtweenTweener](type-SubtweenTweener.md), созданный вручную, не будет работать правильно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-f666a7540c8162"></a>

### `set_delay(delay: float) → SubtweenTweener`

[tween.cpp, строка 931](../source/scene/7c39ede9e3a256.html#f83)

Устанавливает время в секундах, после которого [SubtweenTweener](type-SubtweenTweener.md) начнет запускать субтвин. По умолчанию задержки нет.

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
