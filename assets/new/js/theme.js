(function () {
    var match = document.cookie.match(/(?:^|; )theme=([^;]*)/);
    var theme = match ? match[1].replace(/%22|"/g, "") : "Dark";
    var dark = theme === "System"
        ? window.matchMedia("(prefers-color-scheme: dark)").matches
        : theme !== "Light";
    document.documentElement.setAttribute("data-theme", dark ? "dark" : "light");
})();
