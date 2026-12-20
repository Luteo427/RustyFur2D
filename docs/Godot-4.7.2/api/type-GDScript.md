# GDScript

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Script](type-Script.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gdscript/doc_classes/GDScript.xml)

Скрипт, реализованный на языке программирования GDScript.

Скрипт, реализованный на языке программирования GDScript, сохраненный с расширением `.gd`. Скрипт расширяет функциональность всех объектов, которые его инстанциируют.
Вызов `new` создает новый экземпляр скрипта. `Object.set_script` расширяет существующий объект, если класс этого объекта соответствует одному из базовых классов скрипта.
Если вы ищете встроенные функции GDScript, см. [@GDScript](type-@GDScript.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [GDScript documentation index](../manual/tutorials/scripting/gdscript/index.html)

## Методы

<a id="entry-6810d695948499"></a>

### `new() → Variant`

Модификаторы `vararg`

Возвращает новый экземпляр скрипта.


```
var MyClass = load("myclass.gd")
var instance = MyClass.new()
print(instance.get_script() == MyClass) # Prints true
```

## Реализация в исходниках

- [modules/gdscript/gdscript.cpp](../source/modules/2d47041c61b0e9.html)
- [modules/gdscript/gdscript.h](../source/modules/5e2034a07792f8.html)
