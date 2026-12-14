import init, { AppWrapper as App } from './client/client.js'
await init()

const el = document.querySelector('main')

el.addEventListener('click', (ev) => {
	if (el.classList.contains('disabled')) {
		ev.preventDefault()
		ev.stopPropagation()
	}
})

window.app = new App()
// window.app = new App(el, location.href)

// const datePicker = {
//     input: document.querySelector('#datePicker'),
//     buttonInc: document.querySelector('#datePickerIncrement'),
//     buttonDec: document.querySelector('#datePickerDecrement'),

//     isValid() {
//         return !!this.input.valueAsDate
//     },

//     getDate() {
//         return this.input.valueAsDate.toISOString().split('T')[0]
//     },

//     increment() {
//         const date = this.input.valueAsDate || new Date()
//         date.setDate(date.getDate() + 1)
//         this.input.valueAsDate = date
//         app.refresh()
//     },

//     decrement() {
//         const date = this.input.valueAsDate || new Date()
//         date.setDate(date.getDate() - 1)
//         this.input.valueAsDate = date
//         app.refresh()
//     },
// }
// datePicker.buttonInc.addEventListener('click', () => datePicker.increment())
// datePicker.buttonDec.addEventListener('click', () => datePicker.decrement())

addEventListener('popstate', (ev) => {
	console.log('event', ev)
	app.navigate(location.href, true)
})
