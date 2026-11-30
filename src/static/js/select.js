export function selectable(input, optionGetter) {
    const searchOptions = document.createElement('search-options')

    const setOptions = options => {
        searchOptions.innerHTML = ''

        for (let option of options) {
            const optionEl = document.createElement('search-option')
            optionEl.innerText = option.label
            optionEl.dataset.value = option.value
            optionEl.addEventListener('click', () => {
                input.value = option.label
                input.dataset.value = option.value
                const ev = new Event('select')
                ev.label = option.label
                ev.value = option.value
                input.dispatchEvent(ev)
            })
            searchOptions.appendChild(optionEl)
        }
    }

    input.setOptions = setOptions

    input.addEventListener('keyup', async ev => {
        const data = await optionGetter(ev.target.value)
        setOptions(data)
        input.dataset.value = ''
    })

    input.addEventListener('focus', ev => {
        searchOptions.style.display = 'flex'
        searchOptions.style.left = input.offsetLeft + 'px'
        searchOptions.style.width = input.offsetWidth + 'px'
        searchOptions.style.top = (input.offsetTop + input.offsetHeight) + 'px'
    })
    input.addEventListener('blur', ev => {
        setTimeout(() => {
            searchOptions.style.display = 'none'
        }, 200)
    })
    input.parentElement.insertBefore(searchOptions, input.nextSibling)
}
