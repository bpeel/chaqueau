// Chaqueau
// Copyright (C) 2026  Neil Roberts
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

#pragma once

#include <cppuhelper/implbase6.hxx>

#include <com/sun/star/lang/Locale.hpp>
#include <com/sun/star/lang/XInitialization.hpp>
#include <com/sun/star/lang/XServiceInfo.hpp>
#include <com/sun/star/lang/XServiceName.hpp>
#include <com/sun/star/sheet/LocalizedName.hpp>
#include <com/sun/star/sheet/XAddIn.hpp>
#include <com/sun/star/sheet/XCompatibilityNames.hpp>
#include <uk/co/busydoingnothing/chaqueau/XChaqueauAddIn.hpp>

namespace com::sun::star::uno
{
class XComponentContext;
}

namespace uk::co::busydoingnothing::chaqueau
{
class ChaqueauAddIn
    : public cppu::WeakImplHelper6<css::lang::XInitialization, XChaqueauAddIn,
                                   css::lang::XServiceInfo, css::lang::XServiceName,
                                   css::sheet::XAddIn, css::sheet::XCompatibilityNames>
{
public:
    // XInitialization
    void SAL_CALL initialize(css::uno::Sequence<css::uno::Any> const& args) override;

    // XServiceInfo
    rtl::OUString SAL_CALL getImplementationName() override;
    sal_Bool SAL_CALL supportsService(rtl::OUString const& serviceName) override;
    css::uno::Sequence<rtl::OUString> SAL_CALL getSupportedServiceNames() override;

    // XChaqueauAddIn
    rtl::OUString SAL_CALL gameStart() override;
    rtl::OUString SAL_CALL applyPly(const rtl::OUString& sFen, const rtl::OUString& sPly) override;
    css::uno::Sequence<css::uno::Sequence<rtl::OUString>>
        SAL_CALL displayBoard(const rtl::OUString& sFen, const rtl::OUString& sPov) override;
    rtl::OUString SAL_CALL gameState(const rtl::OUString& sFen) override;
    css::uno::Sequence<css::uno::Sequence<rtl::OUString>>
        SAL_CALL possibleMoves(const rtl::OUString& sFen) override;
    rtl::OUString SAL_CALL normalizePly(const rtl::OUString& sFen,
                                        const rtl::OUString& sPly) override;
    rtl::OUString SAL_CALL symbolPly(const rtl::OUString& sFen, const rtl::OUString& sPly) override;
    sal_Int32 SAL_CALL inCheck(const rtl::OUString& sFen) override;
    rtl::OUString SAL_CALL nextPlayer(const rtl::OUString& sFen) override;
    sal_Int32 SAL_CALL moveNum(const rtl::OUString& sFen) override;
    sal_Int32 SAL_CALL halfMoves(const rtl::OUString& sFen) override;
    sal_Int32 SAL_CALL pieceScore(const rtl::OUString& sFen, const rtl::OUString& sPlayer) override;

    // XServiceName
    rtl::OUString SAL_CALL getServiceName() override;

    // XLocalizable
    void SAL_CALL setLocale(const css::lang::Locale& eLocale) override;
    css::lang::Locale SAL_CALL getLocale() override;

    // XAddIn
    rtl::OUString SAL_CALL getProgrammaticFuntionName(const rtl::OUString& aDisplayName) override;
    rtl::OUString SAL_CALL getDisplayFunctionName(const rtl::OUString& aProgrammaticName) override;
    rtl::OUString SAL_CALL getFunctionDescription(const rtl::OUString& aProgrammaticName) override;
    rtl::OUString SAL_CALL getDisplayArgumentName(const rtl::OUString& aProgrammaticFunctionName,
                                                  sal_Int32 nArgument) override;
    rtl::OUString SAL_CALL getArgumentDescription(const rtl::OUString& aProgrammaticFunctionName,
                                                  sal_Int32 nArgument) override;
    rtl::OUString SAL_CALL
    getProgrammaticCategoryName(const rtl::OUString& aProgrammaticFunctionName) override;
    rtl::OUString SAL_CALL
    getDisplayCategoryName(const rtl::OUString& aProgrammaticFunctionName) override;

    // XCompatibilityNames
    css::uno::Sequence<css::sheet::LocalizedName>
        SAL_CALL getCompatibilityNames(const rtl::OUString& aProgrammaticFunctionName) override;

    static rtl::OUString getImplementationNameStatic();
    static css::uno::Sequence<rtl::OUString> getSupportedServiceNamesStatic();
    static css::uno::Reference<css::uno::XInterface>
    create(const css::uno::Reference<css::uno::XComponentContext>& xContext);

private:
    css::lang::Locale m_aLocale;

    rtl::OUString getIndexedTranslation(const char16_t* sTranslations, sal_Int32 nArgument);
};
}
