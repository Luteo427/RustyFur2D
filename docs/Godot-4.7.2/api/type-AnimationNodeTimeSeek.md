# AnimationNodeTimeSeek

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeTimeSeek.xml)

Узел анимации поиска по времени, используемый в [AnimationTree](type-AnimationTree.md).

Этот узел анимации может использоваться для того, чтобы команда seek выполнялась для любых дочерних элементов графика анимации. Используйте для воспроизведения [Animation](type-Animation.md) с начала или с определенной позиции воспроизведения внутри [AnimationNodeBlendTree](type-AnimationNodeBlendTree.md).
После установки времени и изменения воспроизведения анимации узел поиска времени автоматически переходит в спящий режим на следующем кадре процесса, устанавливая его значение `seek_request` на `-1.0`.



```gdscript
# Включайте детскую анимацию с самого начала.
animation_tree.set("parameters/TimeSeek/seek_request", 0.0)
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/TimeSeek/seek_request"] = 0.0

# Воспроизвести детскую анимацию с 12-секундной отметки времени.
animation_tree.set("parameters/TimeSeek/seek_request", 12.0)
# Альтернативный синтаксис (тот же результат, что и выше).
animation_tree["parameters/TimeSeek/seek_request"] = 12.0
```




```csharp
//Включайте детскую анимацию с самого начала.
animationTree.Set("parameters/TimeSeek/seek_request", 0.0);

// Воспроизвести детскую анимацию с 12-секундной отметки времени.
animationTree.Set("parameters/TimeSeek/seek_request", 12.0);
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Свойства

<a id="entry-7f70b1803ceb04"></a>

### `explicit_elapse`

Тип `bool` · Запись `set_explicit_elapse` · Чтение `is_explicit_elapse` · По умолчанию `true`

Если `true`, выполняются некоторые процессы для обработки ключей между поисками, такие как вычисление корневого движения и поиск ближайшего дискретного ключа.

## Дополнительные методы в дампе Windows

<a id="entry-98dbed1f6c9b48"></a>

### `set_explicit_elapse(enable: bool) → void`

[animation_blend_tree.cpp, строка 1076](../source/scene/5f60b407f682f6.html#f96)

Записывает значение свойства `explicit_elapse`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2d647d8c5b4da"></a>

### `is_explicit_elapse() → bool`

[animation_blend_tree.cpp, строка 1080](../source/scene/5f60b407f682f6.html#f97)

Возвращает значение свойства `explicit_elapse`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)
