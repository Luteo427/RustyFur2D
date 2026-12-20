# CallbackTweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Tweener](type-Tweener.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CallbackTweener.xml)

Вызывает указанный метод после необязательной задержки.

[CallbackTweener](type-CallbackTweener.md) используется для вызова метода в последовательности tweening. См. `Tween.tween_callback` для получения дополнительной информации об использовании.
Tweener завершится автоматически, если целевой объект обратного вызова будет освобожден.
**Примечание:** `Tween.tween_callback` — единственный правильный способ создания [CallbackTweener](type-CallbackTweener.md). Любой [CallbackTweener](type-CallbackTweener.md), созданный вручную, не будет работать правильно.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c56df68d28cf9e"></a>

### `set_delay(delay: float) → CallbackTweener`

[tween.cpp, строка 750](../source/scene/7c39ede9e3a256.html#f68)

Делает вызов обратного вызова задержанным на указанное время в секундах.
**Пример:** Вызов `Node.queue_free` через 2 секунды:


```
var tween = get_tree().create_tween()
tween.tween_callback(queue_free).set_delay(2)
```

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
