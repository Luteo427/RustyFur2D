# MethodTweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Tweener](type-Tweener.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/MethodTweener.xml)

Интерполирует абстрактное значение и передает его методу, вызываемому с течением времени.

[MethodTweener](type-MethodTweener.md) похож на комбинацию [CallbackTweener](type-CallbackTweener.md) и [PropertyTweener](type-PropertyTweener.md). Он вызывает метод, предоставляющий интерполированное значение в качестве параметра. См. `Tween.tween_method` для получения дополнительной информации об использовании.
Tweener завершится автоматически, если целевой объект обратного вызова будет освобожден.
**Примечание:** `Tween.tween_method` — единственный правильный способ создания [MethodTweener](type-MethodTweener.md). Любой [MethodTweener](type-MethodTweener.md), созданный вручную, не будет работать правильно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-988d005a2d62ba"></a>

### `set_delay(delay: float) → MethodTweener`

[tween.cpp, строка 800](../source/scene/7c39ede9e3a256.html#f73)

Устанавливает время в секундах, после которого [MethodTweener](type-MethodTweener.md) начнет интерполяцию. По умолчанию задержки нет.

<a id="entry-08b196f0fb0640"></a>

### `set_ease(ease: int) → MethodTweener`

[tween.cpp, строка 810](../source/scene/7c39ede9e3a256.html#f75)

Аргумент `ease` · Перечисление `Tween.EaseType`

Устанавливает тип используемой плавности из `Tween.EaseType`. Если не установлено, плавность по умолчанию используется из [Tween](type-Tween.md), который содержит этот Tweener.

<a id="entry-8497ebac4cfe37"></a>

### `set_trans(trans: int) → MethodTweener`

[tween.cpp, строка 805](../source/scene/7c39ede9e3a256.html#f74)

Аргумент `trans` · Перечисление `Tween.TransitionType`

Задает тип используемого перехода из `Tween.TransitionType`. Если не задано, используется переход по умолчанию из [Tween](type-Tween.md), который содержит этот Tweener.

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
