# OptimizedTranslation

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Translation](type-Translation.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/OptimizedTranslation.xml)

Оптимизированный перевод.

Оптимизированный перевод. Использует сжатые переводы в реальном времени, что приводит к очень небольшим словарям.
Этот класс не хранит непереведенные строки в целях оптимизации. Поэтому `Translation.get_message_list` всегда возвращает пустой массив, а `Translation.get_message_count` всегда возвращает `0`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-650f11d6bb92a7"></a>

### `generate(from: Translation) → bool`

[optimized_translation.cpp, строка 47](../source/core/42b1937a2378ed.html#f0)

Генерирует и устанавливает оптимизированный перевод на основе заданного ресурса [Translation](type-Translation.md). Возвращает `true` в случае успеха.
**Примечание:** В сообщениях в `from` не следует использовать контекст или множественное число.
**Примечание:** Этот метод предназначен для использования в редакторе. Он ничего не делает при вызове из экспортированного проекта.

## Реализация в исходниках

- [core/string/optimized_translation.compat.inc](../source/core/e0d9b9d6d8cced.html)
- [core/string/optimized_translation.cpp](../source/core/42b1937a2378ed.html)
- [core/string/optimized_translation.h](../source/core/6972e00ef5371d.html)
