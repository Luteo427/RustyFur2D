# InterchangeOpenUSDEditor

[Все модули](README.md)

## `` InterchangeUsdTranslatorBlueprintLibrary:GetDefaultSchemaHandlerEntries ``

Возвращает стандартный список записей обработчиков схем, зарегистрированных с помощью C++, т. е. FSchemaHandlerRegistry::RegisteredHandlerEntries.

Основное применение здесь — получить этот список, изменить его при необходимости и установить в качестве
свойства CustomHandlerEntries объекта по умолчанию класса UInterchangeUsdTranslatorSettings,
который будет использоваться всеми переносами Interchange USD после этого.

`` /Script/InterchangeOpenUSDEditor.InterchangeUsdTranslatorBlueprintLibrary:GetDefaultSchemaHandlerEntries ``

