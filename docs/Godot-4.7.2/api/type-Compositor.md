# Compositor

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Compositor.xml)

Сохраняет атрибуты, используемые для настройки способа визуализации области просмотра.

Ресурс композитора хранит атрибуты, используемые для настройки способа визуализации [Viewport](type-Viewport.md).

**experimental** В будущем будут добавлены дополнительные возможности настройки конвейера рендеринга.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [The Compositor](../manual/tutorials/rendering/compositor.html)

## Свойства

<a id="entry-379c781925eb9a"></a>

### `compositor_effects`

Тип `CompositorEffect[]` · Запись `set_compositor_effects` · Чтение `get_compositor_effects` · По умолчанию `[]`

Пользовательские [CompositorEffect](type-CompositorEffect.md)-ы, которые применяются во время рендеринга видовых экранов с использованием этого композитора.

## Дополнительные методы в дампе Windows

<a id="entry-0d4aacdd7ca6f2"></a>

### `set_compositor_effects(compositor_effects: typedarray::CompositorEffect) → void`

[compositor.cpp, строка 231](../source/scene/9eabae9cda0175.html#f22)

Записывает значение свойства `compositor_effects`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f57ac6cc8d1d8"></a>

### `get_compositor_effects() → typedarray::CompositorEffect`

[compositor.cpp, строка 252](../source/scene/9eabae9cda0175.html#f23)

Возвращает значение свойства `compositor_effects`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/compositor.cpp](../source/scene/9eabae9cda0175.html)
- [scene/resources/compositor.h](../source/scene/cb25e90a22e0ca.html)
