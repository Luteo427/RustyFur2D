# EditorResourceConversionPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorResourceConversionPlugin.xml)

Плагин для добавления пользовательских преобразователей из одного формата ресурсов в другой в контекстном меню выбора ресурсов редактора; например, преобразование [StandardMaterial3D](type-StandardMaterial3D.md) в [ShaderMaterial](type-ShaderMaterial.md).

[EditorResourceConversionPlugin](type-EditorResourceConversionPlugin.md) вызывается, когда контекстное меню вызывается для ресурса в инспекторе редактора. Соответствующие плагины преобразования будут отображаться как пункты меню для преобразования данного ресурса в целевой тип.
Ниже показан пример базового плагина, который преобразует [ImageTexture](type-ImageTexture.md) в [PortableCompressedTexture2D](type-PortableCompressedTexture2D.md).



```gdscript
extends EditorResourceConversionPlugin

func _handles(resource: Resource):
	return resource is ImageTexture

func _converts_to():
	return "PortableCompressedTexture2D"

func _convert(itex: Resource):
	var ptex = PortableCompressedTexture2D.new()
	ptex.create_from_image(itex.get_image(), PortableCompressedTexture2D.COMPRESSION_MODE_LOSSLESS)
	return ptex
```



Чтобы использовать [EditorResourceConversionPlugin](type-EditorResourceConversionPlugin.md), сначала зарегистрируйте его с помощью метода `EditorPlugin.add_resource_conversion_plugin`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-68e42f2417dec1"></a>

### `_convert(resource: Resource) → Resource`

Модификаторы `virtual const`

Принимает входной [Resource](type-Resource.md) и преобразует его в тип, указанный в `_converts_to`. Возвращаемый [Resource](type-Resource.md) является результатом преобразования, а входной [Resource](type-Resource.md) остается неизменным.

<a id="entry-e13336dd80b28a"></a>

### `_converts_to() → String`

Модификаторы `virtual const`

Возвращает имя класса целевого типа [Resource](type-Resource.md), в который этот плагин преобразует исходные ресурсы.

<a id="entry-0ed179574e2b34"></a>

### `_handles(resource: Resource) → bool`

Модификаторы `virtual const`

Вызывается для определения того, может ли данный плагин преобразовать определенный [Resource](type-Resource.md) в целевой тип ресурса.

## Реализация в исходниках

- [editor/plugins/editor_resource_conversion_plugin.cpp](../source/editor/ce5d1b15545ceb.html)
