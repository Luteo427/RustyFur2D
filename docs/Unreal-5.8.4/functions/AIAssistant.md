# AIAssistant

[Все модули](README.md)

## `` AIAssistantSubsystem:ShowContextMenuViaJavaScript ``

Информацию о вызове этой функции из JavaScript см. в NOTE_JAVASCRIPT_CPP_FUNCTIONS в коде C++.

`` /Script/AIAssistant.AIAssistantSubsystem:ShowContextMenuViaJavaScript ``

## `` AIAssistantToolset:GetDockedContext ``

Возвращает информацию о части интерфейса Unreal, с которой связан помощник.
К примеру, если помощник связан с редактором ресурсов схемы, эта функция возвращает
редактируемый ресурс схемы, граф, находящийся в фокусе, и т. д.  Если помощник
закрыт или не связан с редактором ресурсов, блок с информацией будет пустой.

`` /Script/AIAssistant.AIAssistantToolset:GetDockedContext ``

## `` AIAssistantToolset:GetProjectContext ``

Возвращает важную информацию о текущем проекте и (или) текущем пользователе.

`` /Script/AIAssistant.AIAssistantToolset:GetProjectContext ``

## `` AIAssistantWebJavaScriptResultDelegate:HandleResult ``

Обрабатывает результат выполнения.
HandlerId — это уникальный идентификатор выполнения, ResultJson — это результат выполнения или
ошибка в формате JSON, а bResultJsonIsError имеет значение true, если ResultJson содержит ошибку.

`` /Script/AIAssistant.AIAssistantWebJavaScriptResultDelegate:HandleResult ``

