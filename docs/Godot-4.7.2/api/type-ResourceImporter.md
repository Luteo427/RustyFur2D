# ResourceImporter

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ResourceImporter.xml)

Базовый класс для импортеров ресурсов.

Это базовый класс для импортеров ресурсов Godot. Чтобы реализовать собственные импортеры ресурсов с помощью плагинов редактора, см. [EditorImportPlugin](type-EditorImportPlugin.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [Import plugins](../manual/tutorials/plugins/editor/import_plugins.html)

## Методы

<a id="entry-55de30ac3eb94a"></a>

### `_get_build_dependencies(path: String) → PackedStringArray`

Модификаторы `virtual const`

Вызывается, когда редактор профиля компиляции движка хочет проверить, какие параметры сборки нужны импортированному ресурсу. Например, [ResourceImporterDynamicFont](type-ResourceImporterDynamicFont.md) имеет свойство с именем `ResourceImporterDynamicFont.multichannel_signed_distance_field`, которое зависит от движка, который будет собран с модулем "msdfgen". Если бы этот ресурс оказался пользовательским, он бы обрабатывался следующим образом:


```
func _get_build_dependencies(path):
	var resource = load(path)
	var dependencies = PackedStringArray()

	if resource.multichannel_signed_distance_field:
		dependencies.push_back("module_msdfgen_enabled")

	return dependencies
```

## Константы и перечисления

<a id="entry-2f3b18df30ad31"></a>

### `IMPORT_ORDER_DEFAULT`

Значение `0` · Перечисление `ImportOrder`

Порядок импорта по умолчанию.

<a id="entry-ef575bcf8379d6"></a>

### `IMPORT_ORDER_SCENE`

Значение `100` · Перечисление `ImportOrder`

Порядок импорта сцен, который гарантирует, что сцены импортируются *после* всех других основных ресурсов, таких как текстуры. Пользовательские импортеры обычно должны иметь порядок импорта ниже `100`, чтобы избежать проблем при импорте сцен, которые полагаются на пользовательские ресурсы.

## Реализация в исходниках

- [core/io/resource_importer.cpp](../source/core/1402919785e12c.html)
- [core/io/resource_importer.h](../source/core/cbdc13bfe64f2c.html)
