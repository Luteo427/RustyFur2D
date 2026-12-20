#include "AtlasPaletteCommandlet.h"
#include "BlueprintActionDatabase.h"
#include "BlueprintActionFilter.h"
#include "BlueprintActionMenuBuilder.h"
#include "BlueprintActionMenuUtils.h"
#include "Engine/Blueprint.h"
#include "HAL/FileManager.h"
#include "Kismet2/KismetEditorUtilities.h"
#include "Misc/Paths.h"
#include "Serialization/JsonWriter.h"

int32 UAtlasPaletteCommandlet::Main(const FString& Params) {
    FString ClassPath;
    if (!FParse::Value(*Params,TEXT("ParentPath="),ClassPath)) return 1;
    UClass* Parent=LoadObject<UClass>(nullptr,*ClassPath);
    if (!Parent || !FKismetEditorUtilities::CanCreateBlueprintOfClass(Parent)) return 2;
    UBlueprint* BP=FKismetEditorUtilities::CreateBlueprint(Parent,GetTransientPackage(),TEXT("AtlasPaletteBP"),BPTYPE_Normal);
    if (!BP) return 3;
    FBlueprintActionContext Context;
    Context.Blueprints.Add(BP);
    FBlueprintActionDatabase::Get();
    FBlueprintActionMenuBuilder Menu;
    FBlueprintActionMenuUtils::MakePaletteMenu(Context,nullptr,Menu);
    TUniquePtr<FArchive> File(IFileManager::Get().CreateFileWriter(*(FPaths::ProjectSavedDir()/(TEXT("palette-")+Parent->GetName()+TEXT(".jsonl")))));
    if (!File) return 4;
    for (int32 I=0;I<Menu.GetNumActions();++I) {
        auto Action=Menu.GetSchemaAction(I);
        if (!Action.IsValid()) continue;
        FString Text;
        auto J=TJsonWriterFactory<TCHAR,TCondensedJsonPrintPolicy<TCHAR>>::Create(&Text);
        J->WriteObjectStart();
        J->WriteValue(TEXT("name"),Action->GetMenuDescription().ToString());
        J->WriteValue(TEXT("category"),FString::Join(Action->GetCategoryChain(),TEXT("|")));
        J->WriteValue(TEXT("tooltip"),Action->GetTooltipDescription().ToString());
        J->WriteObjectEnd();
        J->Close();
        FTCHARToUTF8 Utf8(*Text);
        File->Serialize((void*)Utf8.Get(),Utf8.Length());
        uint8 NewLine=10;
        File->Serialize(&NewLine,1);
    }
    File->Close();
    return File->IsError() ? 5 : 0;
}
